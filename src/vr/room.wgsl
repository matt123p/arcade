// One ray per eye pixel. All intersections are in LOCAL space, in metres.
struct Panel {
    source:vec4f,
    placement:vec4f,
}
struct Layout {
    center:vec4f,
    normal:vec4f,
    body:vec4f,
    cursor:vec4f,
    transition:vec4f,
    palette:array<vec4f,4>,
    panels:array<Panel,4>,
}
struct Camera {
    rotation: vec4f,
    eye: vec4f,
    slopes: vec4f,
    params: vec4f, // Room, seconds, audio envelope, sRGB target
    panels3d:Layout,
    scores:array<vec4f,11>,
    score_cursor:vec4f,
}
@group(0) @binding(0) var<uniform> cam: Camera;
@group(0) @binding(1) var board: texture_2d<f32>;
@group(0) @binding(2) var linear: sampler;
@group(0) @binding(4) var standings:texture_2d<f32>;
@group(0) @binding(3) var overlay:texture_2d<f32>;
@group(0) @binding(5) var backglass:texture_2d<f32>;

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
// The four colours come directly from the current Acorn Ascent landscape.
// Project onto the nearest cube face. Unlike a cylinder, this has a
// bounded scale even looking straight up or down.
fn starlight(d:vec3f,t:f32)->f32 {
    let a=abs(d);
    var face=d.xy;
    var axis=d.z;
    var offset=0.;
    if a.x>max(a.y,a.z) {
        face=d.yz; axis=d.x; offset=59.;
    } else if a.y>a.z {
        face=d.xz; axis=d.y; offset=118.;
    }
    let grid=face*(24./abs(axis))+vec2f(offset,select(0.,59.,axis<0.));
    let cell=floor(grid);
    let seed=hash(cell);
    if seed<.91+.06*smoothstep(.55,.95,a.y) {return 0.;}
    let jitter=vec2f(hash(cell+3.),hash(cell+9.))-.5;
    let r=length(fract(grid)-.5-jitter*.60);
    return (1.-smoothstep(.018,.105,r))*(.72+.19*sin(t+seed*138.));
}

// Distant peaks, the tree line and near foliage occupy separate radii.
fn ascent(o:vec3f,d:vec3f,stage:i32)->vec3f {
    let t=cam.params.y;
    let pal=cam.panels3d.palette;
    let sky=pal[0].rgb;
    let light=pal[1].rgb;
    let far=pal[2].rgb;
    let near=pal[3].rgb;
    let night=stage==4 || stage==7;
    let frost=stage==6;
    let canyon=stage==2 || stage==5;
    let angle=atan2(d.x,-d.z);
    var c=mix(light,sky,smoothstep(-.04,.62,d.y));
    let sunDir=normalize(vec3f(select(-.73,.73,stage==1 || stage==5 || stage==7),.49,-1.));
    let dist=distance(d,sunDir);
    if d.y>0.0 {
        if night {
            c+=vec3f(.85,.96,1)*starlight(d,t);
            let moon=disk(dist,.072)*(1.-disk(distance(d,sunDir+vec3f(.032,.023,.0)),.064));
            c+=vec3f(.42,.65,1.)*.25*exp(-9.*dist);
            c=mix(c,vec3f(.90,.98,1.),moon);
        } else {
            let clouds=d.xz/(.28+d.y)*2.4-vec2f(t*.02,0.);
            let bank=noise(clouds)+.31*noise(3.*clouds);
            c=mix(c,mix(light,vec3f(1.),.6),.64*smoothstep(.79,.94,bank));
            c=mix(c,vec3f(1.,.9,.67),.45*exp(-7.*dist));
            c=mix(c,vec3f(1.,.97,.74),disk(dist,.071));
            if stage==1 {c=mix(c,near*.5,birds(o,d,t));}
        }
    }
    let ridge=cylinder(o,d,32.);
    let x=ridge.x*18.;
    let slope=fract(x)-.5;
    let height=.25+.18*hash(vec2f(floor(x),5.))-.44*abs(slope);
    if ridge.y<height {
        c=mix(far,near,.48*step(0.,slope));
        let snow=height-ridge.y+.027*noise(d.xz*55.);
        if snow<select(.065,.139,frost) {c=mix(light,vec3f(.92,.99,1.),select(.71,.19,night));}
    }
    let hills=cylinder(o,d,13.);
    let crest=.075+.063*sin(12.*angle)+.047*sin(5.*angle);
    if hills.y<crest {c=mix(near,far,.36);}
    if canyon {
        // Layered red sandstone and a winding stream at the ravine floor.
        let wall=fract(hills.x*13.)-.5;
        let mesa=.09+.16*hash(vec2f(floor(hills.x*13.),2.))-.25*smoothstep(.23,.46,abs(wall));
        if hills.y<mesa {
            let strata=floor(32.*hills.y+sin(angle*13.));
            c=mix(near,far,.46*hash(vec2f(strata,2.))+.17*step(.0,wall));
            if mesa-hills.y<.014 {c=light*.82;}
        }
    }
    if d.y<-.05 {
        let p=o.xz+d.xz*((-1.48-o.y)/d.y);
        var ground=mix(near*.58,near,.36+.54*noise(p*1.7));
        if frost {ground=mix(vec3f(.88,.97,1.),far,.14+.29*noise(p));}
        if canyon {
            ground=mix(near,far,noise(p));
            if abs(p.x-1.3*sin(p.y*.8))<.53 {ground=mix(light,sky,.4+.19*sin(21.*p.y+t));}
        }
        if stage==3 {ground=mix(near,light,.21+.42*noise(p*vec2f(2.,12.)+vec2f(0,t*.52)));}
        c=mix(c,ground,1.-smoothstep(-.16,-.05,d.y));
    }
    if stage==3 {
        let falls=cylinder(o,d,8.);
        let u=fract(falls.x*8.+.5)-.5;
        if falls.y<.14 && falls.y>-.185 {
            let stream=abs(u)+.004*sin(t*2.+falls.y*16.);
            if stream<.11 {
                let water=noise(vec2f(u*143.,falls.y*6.+t*1.9));
                c=mix(vec3f(.27,.79,.94),vec3f(.86,1.,1.),water);
            }else {c=near*.8;}
            if length(vec2f(u,falls.y+.18))<.13+.019*sin(71.*u+t*4.) {c=mix(light,vec3f(1.),.55);}
        }
    }
    if !canyon && d.y<.63 {
        for(var i=0;i<2;i++){
            let r=select(9.,4.7,i==1);
            let row=cylinder(o,d,r);
            let count=select(46.,12.,i==1);
            let col=row.x*count;
            let seed=hash(vec2f(floor(col),r));
            let u=(fract(col)-.5)*6.2831853/count;
            let h=row.y+1.48/r;
            let tall=select(.19+.19*seed,.53+.22*seed,i==1);
            if h<0. || h>tall {continue;}
            let shade=select(.77,.5,i==1);
            let trunk=select(vec3f(.30,.16,.14),near*.4,night);
            if !(stage==3 && i==1) && h<tall*.65 && abs(u)<tall*.037 {c=trunk;}
            if i==1 && stage==3 {
                // Oversized red caps with pale spots along the bank.
                let cap=vec2f(u,h-.29);
                if abs(u)<.039 && h<.29 {c=vec3f(1.,.88,.65);}

                if length(cap*vec2f(1.,1.45))<.18 && cap.y>-.022 {
                    c=mix(vec3f(.78,.13,.23),vec3f(1.,.52,.28),clamp(.4+cap.y*5.-u,0.,1.));
                    if length(fract(cap*16.)-.5)<.19 {c=vec3f(1.,.91,.76);}
                }
                continue;
            }
            if stage==8 {
                let leaf=vec2f(u,h-tall*.76);
                if length(leaf*vec2f(.78,1.))<tall*.237+.018*noise(leaf*28.) {
                    c=mix(near,light,.29+.38*noise(leaf*17.)+.55*leaf.y);
                }
                continue;
            }
            let v=(tall-h)/tall;
            let branch=fract(v*4.);
            let width=tall*(.19*v+.081*branch);
            if v<.83 && abs(u)<width {
                c=near*shade*(.78+.22*step(u,0.)+.18*branch);
                if frost && branch<.45 {c=mix(light,vec3f(1.),.52);}
            }
        }
    }
    if (frost || stage==7 || stage==8) && abs(d.y)<.92 {
        let row=cylinder(o,d,2.65);
        let flakes=vec2f(row.x*68.,row.y*11.+t*select(-.22,.82,frost));
        let seed=hash(floor(flakes));
        let q=fract(flakes)-.5+.24*vec2f(sin(t+seed*52.),cos(seed*27.));
        let r=length(q);
        if seed>.68 {
            if stage==7 {
                c+=vec3f(.92,1.,.23)*(.55+.45*sin(t*1.9+seed*42.))*(disk(r,.048)+.66*exp(-7.*r)*(1.-smoothstep(.12,.255,r)));
            }else{
                c=mix(c,select(vec3f(1.,.68,.4),vec3f(1.),frost),disk(r,.024+.043*seed));
            }
        }
    }
    return c;
}

// A minute-long shower every twenty minutes, shared by both desk games.
fn lakeside(o:vec3f,d:vec3f,wall:vec2f,t:f32)->vec3f {
    let phase=fract(t/1200.)*1200.;
    let rain=smoothstep(1140.,1152.,phase)*(1.-smoothstep(1188.,1200.,phase));
    let sun=normalize(vec3f(-.58,.24,-1.));
    let glow=distance(d,sun);
    let hills=.085+.038*sin(wall.x*43.9823)+.045*noise(d.xz*18.);
    var c=vec3f(.74,.86,.89);
    if d.y>=0. {
        let cloud=d.xz*2.1/(d.y+.19)-vec2f(.033*t,0.);
        let billow=noise(cloud)+.36*noise(cloud*3.);
        c=mix(vec3f(1.,.88,.69),vec3f(.22,.65,.92),smoothstep(.03,.44,d.y));
        c=mix(c,vec3f(1.,.97,.92),smoothstep(.71,.97,billow));
        c+=vec3f(1.,.72,.38)*(.47*exp(-7.*glow)+disk(glow,.045));
        if d.y<hills {
            c=mix(vec3f(.34,.54,.61),vec3f(.66,.76,.81),d.y/hills);
        }
        if d.y<.024+.046*noise(d.xz*37.) {
            c=mix(vec3f(.08,.29,.32),vec3f(.27,.50,.43),noise(d.xz*115.));
        }
        if d.y>.14 {c=mix(c,vec3f(.14,.23,.32),birds(o,d,t));}
        c=mix(c,vec3f(.32,.42,.55)+.15*billow,.78*rain);
    } else {
        // Intersect a world-space lake 1.6 m below the seat. Fade fine
        // features before their spacing falls below a pixel at the horizon.
        let p=o.xz+d.xz*((1.6+o.y)/max(.001,-d.y));
        let nearWater=smoothstep(.036,.19,-d.y);
        let swell=noise(p*vec2f(1.2,3.7)+vec2f(t*.37,-t*.59))-.5;
        let chop=noise(p*vec2f(3.,9.)+vec2f(-t*.65,t*.88))-.5;
        let wave=(swell+chop*.48*nearWater)*nearWater;
        let reflection=-d.y+wave*.22;
        let deep=mix(vec3f(.08,.31,.42),vec3f(.08,.61,.63),nearWater);
        let sky=mix(vec3f(.12,.34,.37),vec3f(.70,.88,.97),smoothstep(hills-.035,hills+.03,reflection));
        c=mix(deep,sky,.87-.53*nearWater)+wave*.23;
        let sparkle=distance(vec3f(d.x+wave*.13,reflection,d.z),sun);
        c+=vec3f(1.,.85,.54)*exp(-18.*sparkle)*(.55+smoothstep(.12,.29,wave));
        c=mix(c,vec3f(.15,.31,.4)+wave*.38,rain*.8);
        if rain>0. {
            let cell=floor(p*1.6);
            let age=fract(t*1.6+hash(cell));
            let q=fract(p*1.6)-.5-.3*(vec2f(hash(cell+2.),hash(cell+7.))-.5);
            c+=.32*rain*nearWater*(1.-age)*(1.-smoothstep(.015,.055,abs(length(q)-age*.32)));
        }
        c=mix(vec3f(.65,.78,.81)-rain*.26,c,smoothstep(.0,.037,-d.y));
    }
    if rain>0. {
        // Short, wind-blown streaks outside the window frames.
        let column=wall.x*420.+wall.y*5.;
        let offset=hash(vec2f(floor(column),1.));
        let drops=vec2f(column,wall.y*9.+t*(3.8+1.3*offset)+offset);
        let seed=hash(floor(drops));
        let q=fract(drops)-vec2f(.16+.68*fract(seed*57.),.5);
        c+=vec3f(.64,.82,1.)*rain*step(.63,seed)*(1.-smoothstep(.04,.15,abs(q.x)))
            *(1.-smoothstep(.06,.30,abs(q.y)))*.55;
    }
    return c;
}

fn study(o:vec3f,d:vec3f,reef:bool)->vec3f {
    let wall=cylinder(o,d,3.4);
    let pane=fract(wall.x*16.);
    var c=mix(vec3f(.17,.22,.26),vec3f(.62,.41,.26),smoothstep(-.55,.84,d.y));
    if abs(wall.y-.08)<.39 && pane>.038 {
        c=lakeside(o,d,wall,cam.params.y);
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
    c+=vec3f(.82,.96,1)*starlight(d,t);
    if id==0 || id==3 {
        let v=d-normalize(vec3f(-.89,.38,-1));
        let r=length(v);
        let light=sqrt(max(0.,.0361-r*r));
        let bands=noise(vec2f(v.x*9.,(v.y+.26*v.x+.14*light)*90.));
        c+=k*.48*exp(-22.*abs(r-.19));
        if r<.19 {c=k*(.25+2.5*light-v.x+bands*.28)+.22*vec3f(.4,.13,.8);}
        if abs(v.y+.31*v.x)<.016 && r<.34 && (r>.19 || v.y+.31*v.x<0.) {c+=k*.62;}
        if id==3 && abs(d.y)<.85 {
            let rocks=vec2f(p.x*32.,p.y*5.)+vec2f(t*.026,0);
            let h=hash(floor(rocks));
            let q=fract(rocks)-.5;
            if h>.64 && length(q)+noise(q*9.)*.09<h*.32 {
                c=mix(c,k*(.29+q.y-q.x),1.-smoothstep(.65,.85,abs(d.y)));
            }
        }
    } else if id==2 {
        let prism=fract(p.x*24.+p.y*.84);
        let hue=.5+.5*cos(vec3f(0,2,4)+p.x*37.699+t*.19);
        c+=hue*((.09+beat*.12)*prism+.38*exp(-80.*abs(prism-.5)))*(1.-smoothstep(.67,.9,abs(d.y)));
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
fn inside(p:vec2f,r:vec4f)->bool {
    return r.z>0. && all(p>=r.xy) && all(p<=r.xy+r.zw);
}
fn pointer(c:vec3f,p:vec2f)->vec3f{
    let r=length(p-cam.panels3d.cursor.xy);
    let ink=mix(c,vec3f(.026,.068,.13),1.-smoothstep(3.,4.,abs(r-9.)));
    let ring=1.-smoothstep(1.,2.,abs(r-9.));
    return mix(ink,vec3f(1.,.88,.47),max(ring,1.-smoothstep(1.,2.5,r)));
}
fn front(p:vec2f)->vec4f{
    return textureSampleLevel(overlay,linear,p/vec2f(1200.,800.),0.);
}
fn surface(p:vec2f)->vec3f{
    let base=textureSampleLevel(board,linear,p/vec2f(1200.,800.),0.);
    let ui=front(p);
    return ui.rgb+(1.-ui.a)*base.rgb;
}
// Card centres and widths are shared with the controller intersection test.
fn score_wall(o:vec3f,d:vec3f)->vec4f {
    var depth=1e6;
    var index=-1;
    var uv=vec2f(0.);
    for(var i=0;i<11;i++){
        let card=cam.scores[i];
        let t=(card.z-o.z)/d.z;
        if card.w<=0. || t<=0. || t>=depth {continue;}
        let p=(card.xy-o.xy-d.xy*t)/(card.w*vec2f(1.,1.25))+.5;
        if any(abs(p-.5)>vec2f(.5)) {continue;}
        depth=t;
        index=i;
        uv=p;
    }
    if index<0 {return vec4f(0.);}
    let cursor=cam.score_cursor;
    let hot=i32(cursor.z)==index+1;
    let cell=vec2f(f32(index%6),f32(index/6));
    let st=(cell+clamp(uv,vec2f(.002),vec2f(.998)))/vec2f(6,2);
    var color=textureSampleLevel(standings,linear,st,0.).rgb;
    let edge=min(uv,1.-uv)*vec2f(480,600);
    let border=1.-smoothstep(3.,6.,min(edge.x,edge.y));
    color=mix(color,select(vec3f(.32,.66,.84),vec3f(1.,.86,.39),hot),border);
    let focus=smoothstep(.84,.94,cam.scores[index].w);
    color*=1.-.62*(cursor.w-focus);
    if hot {
        let r=length((uv-cursor.xy)*vec2f(480,600));
        color=mix(color,vec3f(.05,.08,.16),1.-smoothstep(10.,14.,r));
        color=mix(color,vec3f(1.,.86,.39),1.-smoothstep(2.,4.,min(r,abs(r-9.))));
    }
    return vec4f(color,1.);
}
// Slab intersection in cabinet coordinates. The inclined playfield is z=0.
fn cabinetBox(o:vec3f,d:vec3f,c:vec3f,r:vec3f)->f32{
    let a=(c-o-r)/d;
    let b=(c-o+r)/d;
    let lo=min(a,b);
    let hi=max(a,b);
    let depth=max(lo.x,max(lo.y,lo.z));
    return select(1e6,depth,depth>0. && depth<=min(hi.x,min(hi.y,hi.z)));
}
// The desktop overlay already contains all score, ball and mode text. Read
// the glyph coverage only, then light the amber display behind its own glass.
fn pinballDisplay(q:vec2f)->vec3f {
    var uv=vec2f(184.,184.)+(q-vec2f(270.,311.))*vec2f(.77,.70);
    if q.y>=340. {
        uv=vec2f(184.,228.)+(q-vec2f(270.,354.))*vec2f(.85,.76);
    }
    if q.y>=370. {
        uv=vec2f(184.,263.)+(q-vec2f(270.,384.))*vec2f(.85,.76);
    }
    let pixel=front(uv).a;
    let bloom=front(uv+vec2f(1.6,0.)).a+front(uv-vec2f(1.6,0.)).a
        +front(uv+vec2f(0.,1.6)).a+front(uv-vec2f(0.,1.6)).a;
    let dots=1.-smoothstep(.32,.52,length(fract(q/2.2)-.5));
    let led=mix(.74,1.,dots);
    return vec3f(.075,.022,.012)*led+vec3f(.96,.61,.16)*pixel*led
        +vec3f(.095,.036,.004)*bloom;
}
// Vertical backbox in world space. Only the playfield follows the slope.
fn upright(v:vec3f)->vec3f {
    let tilt=cam.panels3d.normal.yz;
    return vec3f(v.x,dot(v.yz,tilt),dot(v.yz,vec2f(-tilt.y,tilt.x)));
}
fn pinballHead(p:vec3f,d:vec3f)->vec3f {
    let q=vec2f(p.x-330.,426.-p.z);
    let edge=min(q,vec2f(540.,416.)-q);
    let ink=vec3f(.035,.04,.07);
    if p.y<9.99 {
        // The print wraps onto the side cheeks, between metallic bands.
        if p.z>435.9 {return vec3f(.19,.20,.24);}
        let u=(10.-p.y)/144.;
        let uv=vec2f(.5+(u-.5)*.48,clamp(q.y/416.,0.,.62));
        let art=textureSampleLevel(backglass,linear,uv,0.).rgb;
        let band=abs(u-.5);
        if band>.46 {return ink+.21*exp(-150.*abs(band-.475));}
        return mix(ink,art,.53)*(1.-.4*u);
    }
    let rim=min(edge.x,edge.y);
    if rim<0. {
        let bevel=exp(-.7*abs(rim+8.))+.42*exp(-.85*abs(rim+2.));
        return ink+vec3f(.40,.45,.52)*bevel;
    }
    var color=textureSampleLevel(backglass,linear,q/vec2f(540.,416.),0.).rgb;
    if abs(q.x-270.)<159. && abs(q.y-340.)<60. {
        color=pinballDisplay(q);
    } else if q.y<264. {
        // A faint reflection slides across the glass as the player leans.
        let x=q.x+.42*q.y+130.*d.x;
        let sheen=exp(-.00023*(x-135.)*(x-135.))+.52*exp(-.003*(x-212.)*(x-212.));
        color=color*1.13+vec3f(.10,.13,.18)*sheen;
    }
    return color;
}
fn pinball(o:vec3f,d:vec3f)->vec4f {
    let body=cabinetBox(o,d,vec3f(600,400,-86),vec3f(234,394,86));
    let head=cabinetBox(upright(o),upright(d),vec3f(600,-62,196),vec3f(280,72,240));
    var front=1e6;
    var post=1e6;
    for(var i=0;i<2;i++){
        let x=select(362.,838.,i==1);
        front=min(front,cabinetBox(o,d,vec3f(x,401,-49),vec3f(9,396,81)));
        for(var j=0;j<2;j++){
            post=min(post,cabinetBox(o,d,vec3f(x,select(60.,740.,j==1),-355),vec3f(13,13,292)));
        }
    }
    let t=min(min(front,post),min(body,head));
    if t>=1e6{return vec4f(0);}
    let p=o+t*d;
    var color=vec3f(.055,.074,.136);
    if t==head {
        color=pinballHead(upright(p),upright(d));
    } else if t==body && p.z>-.1 {
        color=surface(p.xy);
    } else if t==front || t==post {
        let a=abs(abs(p.x-600.)-238.);
        color=vec3f(.18,.24,.33)+.6*exp(-.23*a);
        if p.z>30. && a<2. {color=vec3f(.24,.93,1.);}
    } else if abs(p.z+48.)<5. || abs(p.z+72.)<2. {
        color=vec3f(.97,.31,.39);
    }
    return vec4f(color,1.);
}
fn scene(d:vec3f,cleared:bool)->vec3f {
    let o=cam.eye.xyz;
    if d.z>.001 {
        let card=score_wall(o,d);
        if card.a>0. {return card.rgb;}
    }
    let id=i32(cam.params.x);
    let desk=id==5 || id==6;
    let k=accent(id);
    let l=cam.panels3d;
    let normal=l.normal.xyz;
    let down=cross(vec3f(1,0,0),normal);
    let delta=l.center.xyz-o;
    let facing=dot(d,normal);
    let depth=dot(delta,normal)/facing;
    let hit=d*depth-delta;
    let pixels=1200./l.center.w;
    let p=vec2f(600,400)+vec2f(hit.x,dot(hit,down))*pixels;
    if l.cursor.w==2. {
        let origin=vec3f(600,400,0)-vec3f(delta.x,dot(delta,down),dot(delta,normal))*pixels;
        let table=pinball(origin,vec3f(d.x,dot(d,down),facing));
        if table.a>0. {return table.rgb;}
        return arcade(o,d,id);
    }
    let border=abs(p-l.body.xy-.5*l.body.zw)-.5*l.body.zw;
    let edge=max(border.x,border.y);
    let popup=l.panels[0].source;
    if !cleared && facing<-.0001 && depth>0. {
        // Parallel planes use the same ray offset as Layout::hit.
        let slope=vec2f(d.x,dot(d,down))*pixels/facing;
        for(var i=0;i<4;i++){
            let panel=cam.panels3d.panels[i];
            let r=panel.source;
            let m=panel.placement;
            if m.w==0. || depth+m.z/facing<=0. {continue;}
            let q=(p+slope*m.z-m.xy)/m.w+r.xy+.5*r.zw;
            if !inside(q,r){continue;}
            if i==0 {
                // Composite the raised menu over the view behind it.
                let ui=front(q);
                let under=textureSampleLevel(board,linear,p/vec2f(1200,800),0.).rgb;
                return pointer(ui.rgb+under*(1.-ui.a),q);
            }
            let dist=abs(q-r.xy-.5*r.zw)-.5*r.zw;
            let trim=max(dist.x,dist.y);
            if i==1 && length(q-r.xy-.5*r.zw)>25. {continue;}
            let rim=select(trim,length(q-r.xy-.5*r.zw)-25.,i==1);
            var color=surface(q);
            if i==2 && id==6 && q.x<70. && q.y<86. {color=surface(vec2f(74.,15.));}
            if inside(q,popup){color=vec3f(.04,.08,.14);}
            return pointer(mix(color,k*.55+.3,smoothstep(-2.,-.4,rim)),q);
        }
        if edge<=0. {
            if inside(p,popup) {
                // Do not leave a second copy of the popup on the board.
                return textureSampleLevel(board,linear,p/vec2f(1200,800),0.).rgb*.72;
            }
            return pointer(surface(p),p);
        }
        if edge<3. {return k*.72+.28;}
        if edge<8. {return vec3f(.055,.093,.145);}
    }
    if desk {return study(o,d,id==6);}
    var c:vec3f;
    if l.normal.w>0. {return ascent(o,d,i32(l.normal.w));}
    if id==7 {c=garden(o,d);} else {c=arcade(o,d,id);}
    if !cleared && depth>0. {
        c+=k*exp(-.038*abs(edge))*(.35+.28*cam.params.z);

    }
    if abs(d.y)>.75 {return c;}
    let particles=cylinder(o,d,2.9);
    let drift=select(-.19,.16,id==7);
    let cells=vec2f(particles.x*64.,particles.y*10.+cam.params.y*drift);
    let seed=hash(floor(cells));
    let q=fract(cells)-.5+.25*vec2f(sin(seed*42.+cam.params.y*.47),cos(seed*28.));
    if seed>select(.69,.94,id==7) {
        let r=length(q);
        c+=(k+.3)*select(.68+cam.params.z,.29,id==7)*(1.-smoothstep(.55,.75,abs(d.y)))*(disk(r,.051)+.49*exp(-10.*r));
    }
    return c;
}
@fragment fn fs(v:Vertex)->@location(0) vec4f {
    let l=cam.panels3d;
    let fx=l.transition.xy;
    if fx.y>=1. {return vec4f(0,0,0,1);}
    if cam.params.x<0. {
        let uv=(v.uv-.5)*cam.params.yz+.5;
        if any(abs(uv-.5)>.5*vec2f(1)){return vec4f(0,0,0,1);}
        let p=uv*vec2f(1200.,800.);
        let layer=screen_smoke(p,fx);
        return vec4f(layer.rgb+(1.-layer.a)*pointer(surface(p),p),1.);
    }
    let q=cam.rotation;
    let ray=vec3f(mix(cam.slopes.xz,cam.slopes.yw,v.uv),-1);
    let d=normalize(ray+2.*cross(q.xyz,cross(q.xyz,ray)+q.w*ray));
    var cloud=Puff(vec3f(0.),0.,false);
    if fx.x>0. {
        // Raise the puff from the board toward the player as it expands.
        let n=l.normal.xyz;
        let delta=l.center.xyz-cam.eye.xyz+n*(.035+.085*fx.x);
        let facing=dot(d,n);
        if facing<-.0001 {
            let hit=d*(dot(delta,n)/facing)-delta;
            let p=vec2f(600,400)+vec2f(hit.x,dot(hit,cross(vec3f(1,0,0),n)))*(1200./l.center.w);
            cloud=puff(p,fx.x);
        }
    }
    let base=clamp(scene(d,cloud.cleared),vec3f(0),vec3f(1));
    var color=mix(base,cloud.color,cloud.density)*(1.-fx.y);
    if cam.params.w>0. {color=pow(color,vec3f(2.2));}
    return vec4f(color,1);
}
