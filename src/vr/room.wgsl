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
// A small flock crosses the sky on a high plane. The wings alternate
// between a shallow glide and a downstroke, staggered across the flock.
fn birds(o:vec3f,d:vec3f,t:f32)->f32 {
    let p=o.xz+d.xz*((5.-o.y)/d.y);
    let u=fract((t+2.)/22.);
    let flight=vec2f(-3.+3.*sin(6.2831853*u),mix(-26.,26.,u));
    if abs(p.y-flight.y)>2. {return 0.;}
    var mask=0.;
    for(var i=0;i<3;i++){
        let n=f32(i);
        let q=p-flight-vec2f(n*1.35,select(0.,1.3,i==1)+.24*sin(t+n));
        let x=abs(q.x)/.54;
        let flap=.47+.52*sin(t*6.2+n*2.);
        let wing=q.y-.36*x*(1.-x)-.27*flap*x*x;
        let width=.075*(1.-x*x);
        mask=max(mask,1.-smoothstep(width-.012,width+.012,abs(wing)));
        mask=max(mask,1.-smoothstep(.062,.085,length(q*vec2f(1.,.43))));
    }
    return mask;
}

fn summerSky(o:vec3f,d:vec3f,t:f32)->vec3f {
    let sun=distance(d,normalize(vec3f(-.56,.493,-1)));
    var c=mix(vec3f(1.,.96,.77),vec3f(.16,.65,.96),smoothstep(-.08,.75,d.y));
    if d.y>.04 {
        // Broad shaded cloud banks with slowly moving scalloped edges.
        let p=d.xz/(d.y+.19)*2.3-vec2f(t*.023,0.);
        let cloud=noise(p)+.38*noise(3.*p)+.12*noise(8.*p);
        let light=smoothstep(.85,1.16,cloud+.07*noise(p*5.));
        let tint=mix(vec3f(.81,.90,.99),vec3f(1.,1.,.96),light);
        c=mix(c,tint,smoothstep(.82,.92,cloud)*smoothstep(.05,.23,d.y));
        c=mix(c,vec3f(1.,.90,.53),.77*exp(-6.*sun));
        c=mix(c,vec3f(1.,.97,.69),disk(sun,.060));
        c=mix(c,vec3f(.12,.21,.32),birds(o,d,t));
    }
    return c;
}

// A continuous distant ridge around the horizon, with sunlit western
// faces and uneven snow lines above the foothills.
fn mountains(sky:vec3f,d:vec3f)->vec3f {
    let angle=atan2(d.x,-d.z);
    let ridge=angle*10./3.14159265;
    let facet=fract(ridge+.5)-.5;
    let rough=noise(d.xz*37.+d.y*11.)-.5;
    let h=.34+.047*sin(7.*angle)+.035*cos(11.*angle)-.33*abs(facet)+.053*rough;
    let y=d.y/max(.001,length(d.xz));
    var c=sky;
    if y<h {
        let sunlit=1.-smoothstep(-.02,.02,facet+.72*(h-y)+rough*.16);
        let rock=mix(vec3f(.40,.52,.70),vec3f(.64,.69,.82),sunlit)+rough*.065;
        let snow=mix(vec3f(.81,.89,1.),vec3f(1.,.99,.94),sunlit);
        let cap=y-.245-.041*sin(angle*7.)-.023*cos(angle*11.)+.065*rough;
        c=mix(rock,snow,smoothstep(-.005,.005,cap));
        c=mix(vec3f(.72,.86,.89),c,smoothstep(.04,.31,y));
    }
    if y<.096+.049*sin(angle*9.)+.03*sin(angle*15.) {c=vec3f(.35,.65,.56);}
    if y<.025+.04*sin(angle*7.)+.023*sin(angle*12.) {c=vec3f(.45,.71,.32);}
    return c;
}

// A rabbit bounds along a path behind the orchard, then stays out of
// sight for the rest of the cycle. Alternate directions between visits.
fn rabbit(bg:vec3f,o:vec3f,d:vec3f,t:f32)->vec3f {
    let cycle=floor(t/29.);
    let u=t-cycle*29.;
    if u>14. || d.z>=-.15 {return bg;}
    let signX=select(-1.,1.,fract(cycle*.5)>.1);
    let p=o+d*((-6.-o.z)/d.z);
    let q=vec2f(signX*p.x-(u-7.)*1.42,p.y+1.25);
    if abs(q.x)>.46 || abs(q.y)>.75 {return bg;}
    let stepPhase=u*14.;
    let hop=max(0.,sin(stepPhase));
    let v=q-vec2f(0.,.14+.15*hop);
    var c=mix(bg,bg*.67,disk(length(q*vec2f(1.,6.)),.30));
    let fur=vec3f(.76,.44,.24);
    if length((v+vec2f(.22,-.04))*vec2f(1.,1.1))<.083 {c=vec3f(1.,.97,.86);}
    for(var i=0;i<2;i++){
        let side=f32(i)*2.-1.;
        let foot=v-vec2f(side*(.10+.074*hop)+.03*cos(stepPhase),-.105);
        if length(foot*vec2f(1.,2.4))<.10 {c=fur*.84;}
        let ear=v-vec2f(.18+.043*side,.25);
        let r=length(vec2f(ear.x+ear.y*(.37+.24*side+.14*hop),ear.y*.29));
        if r<.044 {c=select(fur,vec3f(1.,.70,.59),r<.022);}
    }
    if length(v*vec2f(.64,1.))<.133 {c=select(fur,vec3f(1.,.86,.66),v.y<-.06);}
    if length(v-vec2f(.195,.105))<.125 {c=fur;}
    if length(v-vec2f(.24,.138))<.024 {c=vec3f(.13,.08,.06);}
    return c;
}

fn orchard(bg:vec3f,row:vec2f,t:f32)->vec3f {
    let cell=row.x*12.;
    let seed=hash(vec2f(floor(cell),3.));
    let p=vec2f((fract(cell)-.5)*.52360,row.y);
    var c=bg;
    if p.y<-.21 {
        let shadow=length(vec2f(p.x-.036,5.4*(p.y+.255)));
        c*=.76+.24*smoothstep(.11,.24,shadow);
        if p.y<-.25 {return c;}
    }
    if abs(p.x)>.23 {return c;}
    let trunk=p.x-.012*sin(14.*p.y+seed);
    if abs(trunk)<.021-.035*p.y && p.y<.13 {
        c=mix(vec3f(.55,.31,.15),vec3f(.32,.18,.12),smoothstep(-.02,.02,trunk));
    }
    if abs(abs(trunk)-.77*(p.y+.083))<.013 && p.y<.12 {c=vec3f(.45,.24,.12);}
    let tree=p-vec2f(.005*sin(t*1.1+seed*13.),.097+.10*seed);
    let leaves=noise(tree*36.);
    let crown=min(length(tree*vec2f(1.,1.32))-.177,
                  length(tree-vec2f(-.026,.086))-.132);
    if crown+.030*(leaves-.5)<0. {
        c=mix(vec3f(.07,.37,.20),vec3f(.77,.91,.26),
              clamp(.34+tree.y*2.4+.29*leaves-.98*tree.x,0.,1.));
        let fruit=tree*14.;
        let q=fract(fruit)-.5;
        if hash(floor(fruit))>.55 && length(q)<.19 {
            c=mix(vec3f(.86,.16,.11),vec3f(1.,.64,.19),.42+q.y*2.-q.x);
        }
    }
    return c;
}

// Each row is rooted on the ground. The wind travels around the meadow
// and bends the tips further than the bases of stems and blades.
fn meadow(bg:vec3f,row:vec2f,r:f32,t:f32)->vec3f {
    let y=row.y*r+1.25;
    if y<0. || y>.68 {return bg;}
    var c=bg;
    let phase=18.84956*row.x-t*1.6+r;
    let wind=.075*sin(phase)+.043*sin(phase*2.+t*.5);
    if y<.22 {
        let grass=row.x*floor(44.*r);
        let seed=hash(vec2f(floor(grass),r));
        let h=y/(.08+.14*seed);
        let x=fract(grass)-.5-(seed-.5)*.29-h*h*(wind+.12*seed-.06);
        let blade=min(abs(x),abs(abs(x)-.22*h-.044)+.022);
        if blade<.083*(1.-h) && seed>.13 {
            c=mix(vec3f(.19,.55,.16),vec3f(.78,.90,.31),.45*h+.50*seed);
        }
    }
    let cell=row.x*floor(r*17.);
    let seed=hash(vec2f(floor(cell),r));
    if seed<.38 {return c;}
    let height=.28+.23*seed;
    let bend=wind*y*y/height;
    let p=vec2f((fract(cell)-.5)*.37-bend,y-height);
    if abs(p.x)<.008 && p.y<0. {c=vec3f(.13,.46,.17);}
    if length(vec2f(abs(p.x)-.04,(p.y+.18-abs(p.x)*.72)*2.9))<.056 {c=vec3f(.22,.56,.14);}
    let a=atan2(p.y,p.x);
    let radius=length(p);
    if radius<.069+.016*cos(6.*a+t*.09+seed*6.) {
        c=select(vec3f(1.,.40,.55),vec3f(1.,.99,.91),seed>.69);
        if radius<.028 {c=vec3f(1.,.69,.075);}
    }
    return c;
}

fn garden(o:vec3f,d:vec3f)->vec3f {
    let t=cam.params.y;
    var c=mountains(summerSky(o,d,t),d);
    if d.y<-.01 {
        let p=o.xz+d.xz*((-1.25-o.y)/d.y);
        let grass=.57*noise(p*1.6)+.28*noise(p*12.)+.15*sin(p.x*2.+p.y-t*1.6);
        let lawn=mix(vec3f(.31,.63,.20),vec3f(.78,.91,.32),grass);
        c=mix(c,lawn,1.-smoothstep(-.18,-.01,d.y));
        c=rabbit(c,o,d,t);
    }
    if d.y<.5 {
        c=orchard(c,cylinder(o,d,5.),t);
    }
    if d.y<0. {
        for(var i=0;i<4;i++){
            let r=4.6-f32(i)*.9;
            c=meadow(c,cylinder(o,d,r),r,t);
        }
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
    if id==7 && abs(d.y)>.75 {return c;}
    let p=cylinder(o,d,2.9);
    let drift=select(-.19,.16,id==7);
    let cells=vec2f(p.x*64.,p.y*10.+cam.params.y*drift);
    let seed=hash(floor(cells));
    let q=fract(cells)-.5+.25*vec2f(sin(seed*42.+cam.params.y*.47),cos(seed*28.));
    if seed>select(.69,.94,id==7) {
        let r=length(q);
        c+=(k+.3)*select(.68+cam.params.z,.29*(1.-smoothstep(.55,.75,abs(d.y))),id==7)*(disk(r,.051)+.49*exp(-10.*r));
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
