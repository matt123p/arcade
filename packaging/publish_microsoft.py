"""Submit both Tiny Arcade MSIX files together using the Partner Center submission API."""

import os
from pathlib import Path
from tempfile import TemporaryFile
import time
from zipfile import ZipFile

import requests


def required(key):
    value = os.environ.get(key)
    if not value:
        raise SystemExit(f"Missing {key}")
    return value


def update_packages(draft, packages):
    # Keep the cloned listing, markets, prices and unrelated architectures.
    delivery = draft.get("packageDeliveryOptions") or {}
    if (delivery.get("packageRollout") or {}).get("isPackageRollout"):
        raise SystemExit("Resolve the existing staged rollout in Partner Center first.")
    for old in draft["applicationPackages"]:
        if (old.get("architecture") or "").lower() in ("x64", "arm64"):
            old["fileStatus"] = "PendingDelete"
    for package in packages:
        draft["applicationPackages"].append({
            "fileName": package.name,
            "fileStatus": "PendingUpload",
            "minimumDirectXVersion": "None",
            "minimumSystemRam": "None",
        })
    draft["targetPublishMode"] = "Immediate"


def main():
    version = required("VERSION")
    packages = [Path(f"packages/tinyarcade-{version}-windows-{arch}-store.msix")
                for arch in ("x64", "arm64")]
    for package in packages:
        with ZipFile(package) as msix:
            msix.getinfo("AppxManifest.xml")

    product = required("MS_STORE_PRODUCT_ID")
    tenant = required("MS_TENANT_ID")
    base = "https://manage.devcenter.microsoft.com"
    token = requests.post(f"https://login.microsoftonline.com/{tenant}/oauth2/token", data={
        "grant_type": "client_credentials",
        "resource": base,
        "client_id": required("MS_CLIENT_ID"),
        "client_secret": required("MS_CLIENT_SECRET"),
    }, timeout=60)
    token.raise_for_status()
    headers = {"Authorization": "Bearer " + token.json()["access_token"]}

    def api(method, path="", data=None):
        response = requests.request(method, f"{base}/v1.0/my/applications/{product}{path}",
                                    headers=headers, json=data, timeout=90)
        if not response.ok:
            correlation = response.headers.get("MS-CorrelationId")
            raise SystemExit(f"Partner Center {method} {path} failed: HTTP {response.status_code}, correlation {correlation}")
        return response.json() if response.content else {}

    app = api("GET")
    if app.get("pendingApplicationSubmission"):
        raise SystemExit("A pending submission exists. Resolve it in Partner Center before publishing.")
    if not app.get("lastPublishedApplicationSubmission"):
        raise SystemExit("Complete the first Microsoft Store submission in Partner Center.")

    draft = api("POST", "/submissions")
    path = "/submissions/" + str(draft["id"])
    print(f"Updating Microsoft Store submission {draft['id']}")
    update_packages(draft, packages)
    api("PUT", path, draft)
    # The signed Azure upload URL is sensitive. Never forward the OAuth header or log the URL.
    with TemporaryFile() as stream:
        with ZipFile(stream, "w") as archive:
            for package in packages:
                archive.write(package, package.name)
        stream.seek(0)
        try:
            upload = requests.put(draft["fileUploadUrl"], data=stream,
                                  headers={"x-ms-blob-type": "BlockBlob"},
                                  timeout=600, allow_redirects=False)
        except requests.RequestException:
            raise SystemExit("Package upload failed. Inspect the pending submission.") from None
        if upload.status_code != 201:
            raise SystemExit(f"Package upload failed: HTTP {upload.status_code}")
    api("POST", path + "/commit")
    for _ in range(60):
        status = api("GET", path + "/status")["status"]
        print("Partner Center status:", status)
        if status in ("PreProcessing", "Certification", "Release", "Publishing", "Published"):
            return
        if status != "CommitStarted":
            raise SystemExit("Check the submission in Partner Center before retrying.")
        time.sleep(30)
    raise SystemExit("Commit is still pending. Check Partner Center before retrying.")


if __name__ == "__main__":
    main()
