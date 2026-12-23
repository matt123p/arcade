// One ray per eye pixel. All intersections are in LOCAL space, in metres.
struct Camera {
    rotation: vec4f,
    eye: vec4f,
    slopes: vec4f,
    params: vec4f, // Room, seconds, audio envelope, sRGB target
}
@group(0) @binding(0) var<uniform> cam: Camera;
@group(0) @binding(1) var board: texture_2d<f32>;
@group(0) @binding(2) var linear: sampler;

struct Vertex {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
}
@vertex fn vs(@builtin(vertex_index) i:u32) -> Vertex {
    let uv=vec2f(f32((i<<1u)&2u),f32(i&2u));
    return Vertex(vec4f(uv*vec2f(2,-2)+vec2f(-1,1),0,1),uv);
}
fn hash(p:vec2f)->f32 {
    var v=fract(p.xyx*vec3f(.1031,.1030,.0973));
    v+=dot(v,v.yzx+33.33);
    return fract((v.x+v.y)*v.z);
}
fn noise(p:vec2f)->f32 {
    let i=floor(p);
    let f=smoothstep(vec2f(0),vec2f(1),fract(p));
    return mix(mix(hash(i),hash(i+vec2f(1,0)),f.x),
               mix(hash(i+vec2f(0,1)),hash(i+1),f.x),f.y);
}
fn disk(r:f32, radius:f32)->f32 {
    return 1.-smoothstep(radius-.0015,radius+.0015,r);
}
fn accent(id:i32)->vec3f {
    switch id {
        case 1: {return vec3f(1,.14,.65);}
        case 2: {return vec3f(.45,.37,1);}
        case 3: {return vec3f(1,.59,.24);}
        case 4: {return vec3f(1,.26,.06);}
        case 7: {return vec3f(1,.87,.44);}
        default: {return vec3f(.16,.78,1);}
    }
}
// Wrap distant scenery around the player. A second, closer cylinder gives
// the drifting sparks and petals parallax when the player leans.
fn cylinder(o:vec3f,d:vec3f,r:f32)->vec2f {
    let a=max(.00001,dot(d.xz,d.xz));
    let b=dot(o.xz,d.xz);
    let p=o+d*((sqrt(max(0.,b*b+a*(r*r-dot(o.xz,o.xz))))-b)/a);
    return vec2f(atan2(p.x,-p.z)/6.2831853+.5,p.y/r);
}
fn garden(o:vec3f,d:vec3f)->vec3f {
    let t=cam.params.y;
    let sun=distance(d,normalize(vec3f(-.89,.62,-1)));
    var c=mix(vec3f(1,.99,.78),vec3f(.17,.69,1),smoothstep(-.08,.69,d.y));
    let cloud=noise(d.xz*6.+t*.008)+.4*noise(d.xz*19.);
    c=mix(c,vec3f(1,.99,.95),smoothstep(.76,.98,cloud)*smoothstep(.05,.32,d.y));
    c+=vec3f(1,.86,.4)*(.27*exp(-4.*sun)+disk(sun,.081));
    let hills=cylinder(o,d,24.);
    if hills.y<.02+.13*sin(hills.x*37.7)+.06*sin(hills.x*69.115){
        c=vec3f(.39,.72,.51);
    }
    // Fruit trees, with rounded, dappled crowns and golden highlights.
    let row=cylinder(o,d,5.);
    let x=row.x*12.+.5;
    let tree=vec2f((fract(x)-.5)*.524,row.y-.25*hash(vec2f(floor(x),3.)));
    if abs(tree.x)<.029 && tree.y<.15 {c=vec3f(.49,.29,.15);}
    let leaves=noise(tree*36.);
    let crown=length(tree*vec2f(1.,.83))+.037*leaves;
    if crown<.247 {
        c=mix(vec3f(.13,.47,.24),vec3f(.78,.92,.27),clamp(.42+tree.y*1.9+.33*leaves-.55*tree.x,0.,1.));
        let fruit=tree*10.;
        if hash(floor(fruit))>.56 && length(fract(fruit)-.5)<.17 {c=vec3f(1,.34,.18);}
    }
    if d.y<-.12 {
        let p=o.xz+d.xz*((-1.25-o.y)/d.y);
        let lawn=mix(vec3f(.31,.65,.23),vec3f(.79,.91,.32),.64*noise(p*1.6)+.36*noise(p*12.));
        c=mix(c,lawn,1.-smoothstep(-.23,-.12,d.y));
    }
    let beds=cylinder(o,d,2.2);
    let box=vec2f(beds.x*48.,beds.y*8.);
    let seed=hash(floor(box));
    let flower=fract(box)-.5+vec2f(.09*sin(t+seed*23.),.14*seed);
    if beds.y<-.125 && beds.y>-.625 && seed>.23 {
        let a=atan2(flower.y,flower.x);
        let r=length(flower);
        if r<.24+.064*cos(6.*a){
            c=select(mix(vec3f(1,.36,.52),vec3f(1,1,.92),smoothstep(.45,.75,seed)),vec3f(1,.72,.09),r<.10);
        } else if abs(flower.x)<.029 && flower.y<0. {c=vec3f(.13,.51,.21);}
    }
    return c;
}
fn study(o:vec3f,d:vec3f,reef:bool)->vec3f {
    let wall=cylinder(o,d,3.4);
    let pane=fract(wall.x*16.);
    var c=mix(vec3f(.17,.22,.26),vec3f(.62,.41,.26),smoothstep(-.55,.84,d.y));
    if abs(wall.y-.08)<.39 && pane>.038 {
        c=mix(vec3f(1,.86,.64),vec3f(.31,.72,.85),smoothstep(0.,.5,d.y));
        if wall.y<-.03 {
            let ripple=noise(vec2f(wall.x*174.,wall.y*440.+cam.params.y*.48));
            c=mix(vec3f(.03,.38,.47),vec3f(.51,.94,.89),ripple);
        }
    }
    if d.y<0. {
        let p=o.xz+d.xz*((-.48-o.y)/d.y);
        if abs(p.x)<1.18 && abs(p.y+.73)<.68 {
            let grain=noise(p*vec2f(4.,81.))+noise(p*vec2f(8.,210.))*.32;
            c=mix(vec3f(.31,.14,.078),vec3f(.78,.48,.26),.22+.41*grain);
            c*=.85+.15*smoothstep(.0,.012,abs(fract(p.y*5.)-.5));
            let mat=max(abs(p.x)-.51,abs(p.y+.77)-.355);
            if mat<.012 {c=select(vec3f(.08,.28,.22),vec3f(.04,.24,.35),reef);}
            if abs(mat)<.0025 {c=vec3f(.92,.73,.41);}
            // Porcelain cup, saucer and coffee on the right.
            let cup=p-vec2f(.685,-.72);
            let r=length(cup);
            if r<.113 {c=vec3f(.77,.76,.69)+.13*cos(r*72.);}
            let rim=o.xz+d.xz*((-.38-o.y)/d.y)-vec2f(.685,-.72);
            let axis=rim-cup;
            let closest=cup+axis*clamp(-dot(cup,axis)/max(dot(axis,axis),.00001),0.,1.);
            if length(closest)<.071 {c=vec3f(.84,.79,.68)-vec3f(.28)*length(closest)/.071;}
            if abs(length(rim-vec2f(.076,0))-.026)<.009 {c=vec3f(.89,.86,.73);}
            if length(rim)<.071 {c=vec3f(.99,.94,.86);}
            if length(rim)<.062 {c=vec3f(.21,.09,.054)+.15*smoothstep(.043,.062,length(rim));}
        }
    }
    return c;
}
fn arcade(o:vec3f,d:vec3f,id:i32)->vec3f {
    let k=accent(id);
    let t=cam.params.y;
    let beat=cam.params.z;
    let p=cylinder(o,d,18.);
    let nebula=noise(d.xy*4.+d.z)+.5*noise(d.yz*11.)+.23*noise(d.xz*34.);
    var c=vec3f(.024,.021,.085)+k*(.19*nebula*nebula+.24*exp(-abs(p.y)*5.));
    let stars=vec2f(p.x*512.,p.y*82.);
    c+=vec3f(.82,.96,1)*disk(length(fract(stars)-.5),.084)*step(.87,hash(floor(stars)));
    if id==0 || id==3 {
        let v=d-normalize(vec3f(-.89,.38,-1));
        let r=length(v);
        let light=sqrt(max(0.,.0361-r*r));
        let bands=noise(vec2f(v.x*9.,(v.y+.26*v.x+.14*light)*90.));
        c+=k*.48*exp(-22.*abs(r-.19));
        if r<.19 {c=k*(.25+2.5*light-v.x+bands*.28)+.22*vec3f(.4,.13,.8);}
        if abs(v.y+.31*v.x)<.016 && r<.34 && (r>.19 || v.y+.31*v.x<0.) {c+=k*.62;}
        if id==3 {
            let rocks=vec2f(p.x*32.,p.y*5.)+vec2f(t*.026,0);
            let h=hash(floor(rocks));
            let q=fract(rocks)-.5;
            if h>.64 && length(q)+noise(q*9.)*.09<h*.32 {c=k*(.29+q.y-q.x);}
        }
    } else if id==2 {
        let prism=fract(p.x*24.+p.y*.84);
        let hue=.5+.5*cos(vec3f(0,2,4)+p.x*37.699+t*.19);
        c+=hue*(.09+beat*.12)*prism+hue*.38*exp(-80.*abs(prism-.5));
    } else if id==4 {
        let ridge=.17*noise(vec2f(p.x*56.,4.))+.08*sin(62.832*p.x);
        if p.y<ridge {c=vec3f(.12,.042,.09);}
        if d.y<-.07 {
            let river=o.xz+d.xz*((-1.4-o.y)/d.y);
            c+=k*pow(noise(river*vec2f(2.,11.)+vec2f(0,t*.4)),3.)*.94;
        }
    } else {
        let city=p.x*96.;
        let roof=.39*hash(vec2f(floor(city),1.));
        if p.y<roof {
            c=vec3f(.056,.024,.12)+k*step(.85,hash(floor(vec2f(city*5.,p.y*90.))))*.48;
        }
        if d.y<-.09 {
            let street=o.xz+d.xz*((-1.5-o.y)/d.y);
            let grid=abs(fract(street)-.5);
            c=vec3f(.095,.021,.14)+k*exp(-56.*min(grid.x,grid.y))*(.53+beat*.24);
        }
    }
    return c;
}
fn scene(d:vec3f)->vec3f {
    let o=cam.eye.xyz;
    let id=i32(cam.params.x);
    let desk=id==5 || id==6;
    let k=accent(id);
    let normal=select(vec3f(0,0,1),vec3f(0,.8660254,.5),desk);
    let center=select(vec3f(0,-.13,-1.65),vec3f(0,-.317,-.77),desk);
    let size=select(vec2f(1.92,1.28),vec2f(.96,.64),desk);
    let depth=dot(center-o,normal)/dot(d,normal);
    let hit=o+depth*d-center;
    let local=vec2f(hit.x,select(-hit.y,.8660254*hit.z-.5*hit.y,desk))/size;
    let edge=max(abs(local.x),abs(local.y))-.5;
    if depth>0. && edge<=0. {return textureSampleLevel(board,linear,local+.5,0.).rgb;}
    if desk {
        if depth>0. && edge<.014 {return vec3f(.84,.65,.36);}
        if depth>0. && edge<.025 {return vec3f(.12,.065,.04);}
        return study(o,d,id==6);
    }
    var c:vec3f;
    if id==7 {c=garden(o,d);} else {c=arcade(o,d,id);}
    if depth>0. {
        c+=k*exp(-29.*abs(edge))*(.35+.28*cam.params.z);
        if edge<.004 {return k*.75+.25;}
    }
    let p=cylinder(o,d,2.9);
    let drift=select(-.19,.16,id==7);
    let cells=vec2f(p.x*64.,p.y*10.+cam.params.y*drift);
    let seed=hash(floor(cells));
    let q=fract(cells)-.5+.25*vec2f(sin(seed*42.+cam.params.y*.47),cos(seed*28.));
    if seed>.69 {
        let r=length(q);
        c+=(k+.3)*(.68+cam.params.z)*(disk(r,.051)+.49*exp(-10.*r));
    }
    return c;
}
@fragment fn fs(v:Vertex)->@location(0) vec4f {
    if cam.params.x<0. {
        let uv=(v.uv-.5)*cam.params.yz+.5;
        if any(abs(uv-.5)>.5*vec2f(1)){return vec4f(0,0,0,1);}
        return textureSampleLevel(board,linear,uv,0.);
    }
    let q=cam.rotation;
    let ray=vec3f(mix(cam.slopes.xz,cam.slopes.yw,v.uv),-1);
    let d=normalize(ray+2.*cross(q.xyz,cross(q.xyz,ray)+q.w*ray));
    var color=clamp(scene(d),vec3f(0),vec3f(1));
    if cam.params.w>0. {color=pow(color,vec3f(2.2));}
    return vec4f(color,1);
}
