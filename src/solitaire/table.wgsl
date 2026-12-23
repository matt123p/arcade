@group(0) @binding(6) var demo: texture_2d<f32>;
@group(0) @binding(5) var fps: texture_2d<f32>;
@group(0) @binding(0) var atlas: texture_2d_array<f32>;
@group(0) @binding(1) var filtered: sampler;
@group(0) @binding(2) var landscape: texture_2d<f32>;
@group(0) @binding(4) var circuit: texture_2d<f32>;
@group(0) @binding(3) var controls: texture_2d<f32>;

struct Varying {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
    @location(1) tint: vec4f,
    @location(2) @interpolate(flat) kind: i32,
};

// eye.xyz is in board-local metres, eye.w is the distance to the
// reference plane. A zero distance keeps the desktop projection unchanged.
struct Projection {
    eye: vec4f,
    // Board width, reference centre Y, geometry type, first actor vertex.
    field: vec4f,
}
@group(0) @binding(7) var<uniform> projection: Projection;
@vertex fn vs(@builtin(vertex_index) index:u32, @location(0) pos:vec3f, @location(1) uv:vec2f,
              @location(2) tint:vec4f, @location(3) kind:i32) -> Varying {
    let e=projection.eye;
    let f=projection.field;
    var xy=pos.xy;
    if e.w>0. && f32(index)>=f.w {
        // Reproject the mesh at its authored Z onto the playfield for
        // this eye. At the reference seat the logical XY stays unchanged.
        var z=(.5-pos.z)*3000.;
        var lift=.047+clamp(z*.00064,-.031,.068);
        if f.z==1. {
            // Undo the original table tilt to recover the stack height.
            z=z*cos(.405)+pos.y*400.*sin(.405);
            lift=.003+clamp(z*.00055,0.,.034);
        } else if f.z==2. {
            lift=.009;
        }
        let halfSize=vec2f(.5,1./3.)*f.x;
        let local=pos.xy*halfSize+vec2f(0.,f.y);
        xy+=(e.z*local/e.w-e.xy)*lift/max(.1,e.w-e.z-lift)/halfSize;
    }
    return Varying(vec4f(xy,pos.z,1.),uv,tint,kind);
}

// Coordinates in this section use the illustrations' 100 by 140 grid.
// Each clock wraps at 2π. Whole frequencies and wrapping rows avoid jumps.
const TAU = 6.28318530718;
const SIZE = vec2f(100.,140.);

fn inside_frame(p:vec2f) -> f32 {
    let d = min(p, SIZE-p);
    return smoothstep(6.,10.,min(d.x,d.y));
}

fn snow(p:vec2f, t:f32, rows:f32, cols:f32, radius:f32, speed:f32) -> f32 {
    let cells = vec2f(cols,rows);
    let q = p/SIZE*cells - vec2f(0.,t*speed/TAU);
    // Only one flake can reach this pixel from its cell. Column and row
    // determine its size, path and initial position independently.
    let cell = floor(q);
    let row = cell.y - rows*floor(cell.y/rows);
    let seed = (cell.x + row*cols + rows*12.)*1.715;
    let rnd = fract(sin(seed*vec3f(1.1,2.2,4.5))*1251.31);
    let center = vec2f(0.5) + (rnd.xy-0.5)*vec2f(0.46,0.72)
                 + vec2f(0.13*sin(t*2.+seed)+0.05*sin(t),0.);
    let delta = (fract(q)-center)*SIZE/cells;
    let r = radius*(0.69+0.52*rnd.z);
    return 1.-smoothstep(r-0.55,r+0.55,length(delta));
}

// Mask the shoreline in each illustration. No waves cross the printed
// border, boat, trees or sand.
fn water_mask(mode:i32,p:vec2f) -> f32 {
    let x=p.x;
    let y=p.y;
    if mode == BOATS {return smoothstep(87.,93.,y);}
    if mode == NIGHT {
        let half_width=max(0.,(109.-y)*0.74);
        return smoothstep(83.,85.,y)*(1.-smoothstep(half_width,half_width+3.,abs(x-50.)));
    }
    if mode == EVENING {
        return smoothstep(87.,90.,y)*(1.-smoothstep(106.+0.34*x,109.+0.34*x,y))
            * smoothstep(10.,22.,min(x,100.-x));
    }
    if mode == HOLIDAY {
        let beach = smoothstep(89.+0.28*x,93.+0.28*x,y);
        let bay = smoothstep(73.,78.,x)*smoothstep(68.,72.,y);
        return max(beach,bay);
    }
    return 0.;
}

fn card_back(i:Varying,dx:vec2f,dy:vec2f) -> vec4f {
    let mode=i32(round(i.tint.y));
    let layer=52+mode*2;
    let active_motion=i.tint.w>=0.;
    let t=max(0.,i.tint.w);
    let p=i.uv*SIZE;
    let edge=inside_frame(p);
    var paper=p;
    var sprite=p;
    var gain=1.;
    let pulse=0.5+0.5*sin(2.*t+dot(i.uv,vec2f(12.,17.)));
    let glint=0.06+0.87*pulse*pulse;
    // Leave room for displaced samples as well as the corner ornaments.
    let margin=smoothstep(11.,16.,min(min(p.x,100.-p.x),140.-p.y));
    let water=water_mask(mode,p)*margin;
    if active_motion {
        if water>0. {
            // Two crossing wave trains bend the wave crests and reflections.
            let a=p.x*0.126+p.y*0.48-2.*t;
            let b=p.x*0.19-p.y*0.35+3.*t;
            let displacement=vec2f(1.8*sin(a)+0.9*cos(b),0.92*sin(b)+0.50*cos(a));
            paper+=water*displacement;
            sprite+=water*(displacement+vec2f(2.5*cos(p.y*0.27-2.*t),0.5*sin(a)));
            gain=water*(0.48+0.32*sin(a+0.9*cos(b)));
        } else if mode==DAY {
            sprite-=vec2f(1.1*sin(t),2.4*sin(t+0.5));
        } else if mode==MORNING {
            sprite-=vec2f(8.*sin(t),2.*sin(2.*t+0.8));
        } else if mode==SUMMER {
            sprite-=vec2f(9.*sin(t),3.4*cos(t*2.)+0.8*sin(6.*t));
        } else if mode==EASTER {
            // A quick blink and a softer second one.
            gain=max(smoothstep(0.986,0.999,cos(t)),smoothstep(0.991,0.999,cos(t-2.75)));
        } else if mode==PLANES {
            let clouds=smoothstep(94.,104.,p.y)*margin;
            paper.x+=clouds*(3.*sin(t+p.y*0.07)+0.6*cos(2.*t));
            gain=pow(0.5+0.5*sin(t*3.),6.);
        } else if mode==CARS {
            gain=0.45+0.43*sin(t*2.);
        } else if mode==WINTER {
            gain=0.4+0.2*sin(t+p.x);
        } else if mode!=XMAS {
            gain=glint;
        }
    }
    var rgb=textureSampleGrad(atlas,filtered,paper/SIZE,layer,dx,dy).rgb;
    var fx=textureSampleGrad(atlas,filtered,sprite/SIZE,layer+1,dx,dy);
    if !active_motion && mode!=DAY && mode!=MORNING && mode!=SUMMER {gain=0.;}

    if mode==XMAS {
        // Unpack the individual bulb's animation from the painted mask.
        let code=fx.rg/max(0.001,fx.a);
        let phase=TAU*code.x;
        let rate=round(code.y*5.1);
        let twinkle=0.5+0.5*cos(t*rate+phase+0.45*sin(t+phase));
        let light=pow(twinkle,3.);
        let warm=mix(vec3f(1.,0.72,0.25),vec3f(1.,1.,0.91),light);
        fx=vec4f(warm,1.)*fx.a*(0.05+0.95*light);
    }
    rgb=mix(rgb,rgb*(1.-fx.a)+fx.rgb,gain*edge);
    if active_motion && mode==WINTER {
        let far=snow(p,t,6.,5.,0.94,3.)*0.72;
        let near=snow(p,t,4.,3.,1.48,4.)*0.96;
        rgb=mix(rgb,vec3f(1.),max(near,far)*edge);
    }
    if active_motion && mode==CARS {
        let glass=smoothstep(70.,72.,p.y)*(1.-smoothstep(79.,80.,p.y))
            * smoothstep(31.,34.,p.x)*(1.-smoothstep(57.,61.,p.x));
        let shine=1.-smoothstep(0.4,4.,abs(p.x+0.4*(p.y-76.)-45.-21.*sin(t)));
        rgb=mix(rgb,vec3f(1.),0.75*glass*shine);
    }
    // The gallery already paints the frame and its rounded corners.
    if i.kind == -6 {return vec4f(rgb,1.)*edge;}
    return vec4f(rgb*i.tint.x,1.);
}

@fragment fn fs(i:Varying) -> @location(0) vec4f {
    // Compute derivatives before fragment-dependent branches for portable mip selection.
    let dx=dpdx(i.uv);
    let dy=dpdy(i.uv);
    // Most launcher fragments are solid mesh colors or cached artwork.
    if i.kind == -1 { return i.tint; }
    if i.kind == -3 { return textureSampleLevel(controls,filtered,i.uv,0.) * i.tint; }
    if i.kind == -7 { return textureSampleLevel(circuit,filtered,i.uv,0.) * i.tint; }
    if i.kind == -35 { return screen_smoke(i.uv,i.tint.xy); }
    if i.kind == -34 { return textureSampleLevel(demo,filtered,i.uv,0.); }
    if i.kind == -33 { return textureSampleLevel(fps,filtered,i.uv,0.); }
    if i.kind == -32 {
        let d = length(vec2f(max(abs(i.uv.x) - i.tint.w, 0.), i.uv.y));
        let edge = max(0.32, 0.55 * length(dx));
        let core = 1. - smoothstep(1. - edge, 1. + edge, d);
        let halo = 0.32 * exp2(-0.14 * d * d);
        // The glow adds light without darkening other lines at intersections.
        return vec4f(i.tint.rgb * (core + halo), core);
    }
    if i.kind <= -11 {
        let lights = neon(-11 - i.kind, i.uv, i.tint.x);
        return vec4f(neon_palette(lights, i32(round(i.tint.y))), 1.);
    }
    if i.kind == 52 || i.kind == -6 {return card_back(i,dx,dy);}
    if i.kind >= 0 {
        var uv = i.uv;
        var scale = 1.;
        if i.tint.w < 1. && uv.y < 0.16 && uv.x < 0.42 {
            scale = 1. / i.tint.w;
            uv = min(uv / i.tint.w, vec2f(0.42, 0.155));
        }
        let texel = textureSampleGrad(atlas,filtered,uv,i.kind,dx*scale,dy*scale);
        return vec4f(texel.rgb * i.tint.rgb, 1.);
    }
    if i.kind == -9 {
        let falloff = max(0., 1.-dot(i.uv,i.uv));
        return i.tint * falloff * falloff;
    }
    if i.kind == -2 {
        let sky = textureSampleLevel(landscape,filtered,i.uv,0.).rgb;
        let value = dot(sky,vec3f(0.25,0.55,0.2));
        let tinted = value * (vec3f(0.37) + 2.0*i.tint.rgb);
        return vec4f(mix(sky,tinted,i.tint.a),1.);
    }
    // Signed distance from a rounded card. Shadows widen as the card lifts.
    let d = abs(i.uv) - vec2f(54.,76.);
    let edge = length(max(d,vec2f(0.))) + min(max(d.x,d.y),0.) - 8.;
    if i.kind == -4 {
        let a = (1. - smoothstep(-i.tint.x,i.tint.x,edge))*i.tint.w;
        return vec4f(0.,0.018*a,0.042*a,a);
    }
    let a = (1. - smoothstep(0.,2.,abs(edge-3.)))*i.tint.w;
    if a < 0.01 { discard; }
    return vec4f(i.tint.rgb*a,a);
}
