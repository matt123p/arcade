// Arcade lights. Coordinates are in playfield heights, positive Y down.
// All scenes use the same elapsed time in seconds.
const CYAN = vec3f(0.03, 0.89, 1.);
const MINT = vec3f(0.04, 1., 0.56);
const BLUE = vec3f(0.15, 0.26, 1.);
const VIOLET = vec3f(0.56, 0.13, 1.);
const MAGENTA = vec3f(1., 0.045, 0.55);
const AMBER = vec3f(1., 0.48, 0.045);
const DARK_SKY = vec3f(0.025, 0.022, 0.105);

fn glow(d: f32, w: f32) -> f32 {
    let x = d/w;
    return 1./(1.+x*x);
}

fn tube(d: f32) -> f32 {
    return 0.68*glow(d,0.002) + 0.32*glow(d,0.013);
}

fn spin(p: vec2f, a: f32) -> vec2f {
    return p*cos(a) + vec2f(-p.y,p.x)*sin(a);
}

fn noise_id(p: vec2f) -> f32 {
    let q = fract(p*vec2f(0.1031,0.11369));
    let v = q + dot(q,q.yx+19.19);
    return fract(v.x*v.y);
}

fn rainbow(h: f32) -> vec3f {
    return 0.5+0.5*cos(TAU*(vec3f(h)+vec3f(0.,0.667,0.333)));
}

// Inverse distance gives the rails and rows a common vanishing point.
fn runway(p: vec2f, t: f32, col: vec3f) -> vec3f {
    let z = 1./(p.y+0.09);
    let cell = fract(vec2f(p.x*z*2.7,z*0.76+t*0.48)+0.5)-0.5;
    let grid = min(abs(cell.x),abs(cell.y))/z;
    return DARK_SKY + col*(0.38*glow(grid,0.005)+0.25*glow(p.y,0.052));
}

fn hills(p: vec2f, t: f32, col: vec3f, sky: vec3f) -> vec3f {
    var c = sky;
    for (var i=0; i<2; i++) {
        let k = f32(i);
        let x = p.x + t*(0.012+0.009*k)+k;
        let y = p.y + (abs(fract(x*3.)-0.5)*0.16 +
            abs(fract(x*7.5)-0.5)*0.09 + abs(fract(x*17.)-0.5)*0.018)
            - k*0.055;
        c = mix(c,DARK_SKY + col*(0.15-0.09*k),smoothstep(-0.002,0.,y));
        c += col*tube(y)*0.64;
    }
    return c;
}

fn lasers(p: vec2f, t: f32) -> vec3f {
    let a = atan2(p.x, abs(p.y)+0.001);
    let sweep = a*7. + 2.2*sin(t*0.67);
    return rainbow(0.57+a*0.32+t*0.045) * 0.28 *
        (glow(sin(sweep),0.12)+0.45*glow(sin(sweep),0.46));
}

fn nova_sky(id: i32, p: vec2f, t: f32) -> vec3f {
    var c = DARK_SKY;
    switch id {
        case 0: { // Candy Saturn
            c += mix(VIOLET,MAGENTA,0.5+p.y)*glow(p.y-0.19,0.2)*0.49;
            let q = spin(p-vec2f(0.51+0.045*cos(t*0.27),-0.06+0.02*sin(t*0.53)),0.31+0.09*sin(t*0.45));
            let d = length(q)-0.207;
            let ring = length(q*vec2f(1.,4.2))-0.34;
            let lat = q.y+0.28*q.x*q.x;
            let stripe = 0.45+0.26*sin(48.*lat+t)+0.21*sin(104.*lat+t*1.3);
            let planet = mix(BLUE,MAGENTA,stripe)*(0.4-q.y*1.6);
            c = mix(c,planet,1.-smoothstep(-0.002,0.,d));
            c += mix(CYAN,MAGENTA,0.5+q.y*2.)*(tube(d)+0.4*glow(d,0.036));
            if q.y>0. || d>0. {
                c += mix(MAGENTA,CYAN,0.5+q.x)*0.78*
                    (glow(ring,0.014)+tube(ring-0.038)+0.6*tube(ring+0.064));
            }
            c = hills(p-vec2f(0.,0.275),t,VIOLET,c);
        }
        case 1: { // Twin stars and their orbital trails
            let q = spin(p,0.17);
            let orbit = q*vec2f(1.,2.65);
            let r = length(orbit);
            let a = atan2(orbit.y,orbit.x)+t*0.58;
            c += mix(CYAN,MAGENTA,0.5+0.5*cos(a))*(0.35*tube(r-0.43)+
                0.32*tube(r-0.52-0.056*sin(8.*a))+0.24*glow(r-0.43,0.16));
            for (var i=0; i<2; i++) {
                let side = f32(i)*2.-1.;
                let star = q-vec2f(0.43*cos(t*0.58),-0.162*sin(t*0.58))*side;
                let d = length(star);
                let hue = select(CYAN,MAGENTA,i==1);
                let core = d-0.078;
                c += hue*(0.52*glow(d,0.124)+0.64*tube(core)+
                    0.19*glow(core+0.022,0.008)+
                    0.31*glow(star.y,0.002)*glow(star.x,0.25));
            }
        }
        case 2: { // Rooftop rave
            c += VIOLET*0.38*glow(p.y-0.1,0.24);
            c += lasers(vec2f(abs(p.x)-0.44,p.y-0.19),t);
            for (var i=0; i<2; i++) {
                let k = f32(i);
                let b = (p.x+t*(0.009+0.01*k))*(16.-5.*k)+k;
                let seed = noise_id(vec2f(floor(b),k));
                let roof = p.y-0.13+seed*0.37-k*0.16;
                if roof>0. && fract(b)>0.04 {
                    let w = vec2f(fract(b)*6.,roof*56.);
                    let light = noise_id(floor(w)+floor(b));
                    let on = step(0.56,light)*step(0.42,fract(w.x))*step(0.43,fract(w.y));
                    let hue = mix(MAGENTA,CYAN,seed);
                    c = DARK_SKY + hue*(0.065+0.48*on*(0.6+0.4*sin(t*3.+light*54.))+
                        0.74*tube(roof)+0.23*glow(fract(b)-0.04,0.03));
                }
            }
        }
        case 3: { // Polar curtains
            let x = p.x*5. + t*0.42;
            let y = p.y-0.089*sin(x)-0.034*sin(3.2*x-t);
            let folds = 0.72+0.18*cos(x*21.)+0.1*cos(x*57.+t);
            let col = mix(MINT,BLUE,0.5+0.5*sin(x*1.2+y*7.));
            c += col*folds*0.88*glow(y,select(0.23,0.015,y>0.));
            c += CYAN*0.34*glow(y-0.058,0.011);
            c = hills(p-vec2f(0.,0.21),t,CYAN,c);
        }
        case 4: { // Accretion disc
            let q = spin(p,-0.14+0.1*sin(0.4*t));
            let d = length(q)-0.163;
            let disk = length(q*vec2f(1.,6.));
            let plasma = 0.67+0.23*sin(disk*79.-t*4.)+0.1*sin(disk*192.+t*2.);
            c += mix(AMBER,MAGENTA,min(1.,disk))*glow(disk-0.27,0.32)*plasma;
            c += MAGENTA*glow(d,0.08)*0.38;
            c *= smoothstep(-0.01,0.001,d);
            c += AMBER*0.88*(tube(d)+0.62*glow(d,0.025));
            c += MAGENTA*tube(d-0.037)*0.58;
            c += AMBER*glow(q.y-0.051*glow(q.x,0.19),0.007)*glow(q.x,0.53);
        }
        case 5: { // Pinwheel nebula
            let q = spin(p,0.38)*vec2f(1.,1.5);
            let r = length(q);
            let a = atan2(q.y,q.x)+t*0.21;
            let arms = 3.*a+17.*r+0.46*sin(7.*a+33.*r+t);
            let dust = noise_id(floor(spin(q,t*0.06)*310.));
            let gas = (0.5+0.5*cos(arms))*(0.24+0.52*dust+0.19*cos(arms*3.));
            c += mix(VIOLET,CYAN,0.5+0.5*sin(3.*a+11.*r))*(0.2+gas)*glow(r,0.45);
            c += MAGENTA*(glow(r,0.12)+0.28*tube(r-0.24+0.072*sin(arms)));
        }
        case 6: { // Scanning an alien system
            let q = p*2.9;
            let r = length(q);
            let a = atan2(q.y,q.x);
            let sweep = fract((a-t*0.67)/TAU);
            let grid = min(abs(fract(q.x*4.+0.5)-0.5),abs(fract(q.y*4.+0.5)-0.5));
            c += MINT*(0.09*glow(grid,0.013)+0.24*glow(sin(r*12.57),0.046)
                +glow(r,1.1)*(0.12+0.56*pow(sweep,8.)));
            c += CYAN*(0.64*tube((r-1.)*0.33)+0.22*glow(sin(a*60.),0.18)*glow(r-0.94,0.04));
            for (var i=1; i<=5; i++) {
                let f = f32(i);
                let d = length(q-spin(vec2f(f*0.31,0.),f*4.+t*0.13));
                c += MAGENTA*(glow(d,0.024)+0.56*tube((d-0.145)*0.34));
            }
        }
        case 7: { // Hyperspace
            let q = spin(p,0.22*sin(t*0.45));
            let r = max(0.004,length(q));
            let a = atan2(q.y,q.x);
            let lane = a*84./TAU;
            let seed = noise_id(vec2f(floor(lane),0.));
            let streak = fract(log(r)*0.66-t*(0.42+seed)+seed*72.);
            c += CYAN*glow(fract(lane)-0.5,0.05)*glow(streak-0.5,0.145)*smoothstep(0.06,0.38,r);
            let hex = max(abs(q.x)*0.866+abs(q.y)*0.5,abs(q.y));
            let gate = fract(log(max(hex,0.01))-t*0.62);
            c += mix(BLUE,MAGENTA,0.5+0.5*sin(a*6.+t))*(0.25+glow(gate-0.5,0.024)*0.94)*smoothstep(0.,0.18,r);
            c += BLUE*glow(r,0.083);
        }
        case 8: { // Moon caravan
            c += mix(MAGENTA,AMBER,smoothstep(-0.18,0.24,p.y))*glow(p.y-0.14,0.28)*0.53;
            for (var i=0; i<3; i++) {
                let f = f32(i)-1.;
                let q = p-vec2f(f*0.47,0.042*sin(t*0.48+f*2.));
                let radius = 0.17-abs(f)*0.072;
                let d = length(q)-radius;
                let cut = length(q-vec2f(0.06*cos(t*0.52+f),-0.041))-radius;
                c = mix(DARK_SKY+MAGENTA*0.1+AMBER*0.69*smoothstep(-0.003,0.,cut),c,smoothstep(-0.002,0.,d));
                c += MAGENTA*(0.63*tube(d)+0.3*glow(d,0.036));
            }
            let dune = p.y-0.174-0.04*sin(p.x*10.+t*0.33);
            c = mix(c,DARK_SKY+VIOLET*0.28*glow(sin(dune*105.-t),0.24),smoothstep(0.,0.004,dune));
            c += MAGENTA*tube(dune);
        }
        default: { // Supernova shock front
            let r = length(p);
            let a = atan2(p.y,p.x)+t*0.14;
            let edge = r-0.24-0.027*sin(a*7.+t)-0.012*sin(a*28.);
            let rays = pow(abs(sin(a*17.+2.*sin(a*7.))),12.);
            c += mix(MAGENTA,AMBER,0.5+0.5*cos(a*6.))*(0.2+0.47*rays+0.8*glow(edge,0.035))*glow(r,0.52);
            c += CYAN*(glow(r,0.094)+0.51*tube(edge+0.037));
        }
    }
    return c;
}

fn box_edge(p: vec2f, half_size: vec2f) -> f32 {
    let d = abs(p)-half_size;
    return max(d.x,d.y);
}

fn palm(p: vec2f, t: f32) -> f32 {
    let x = p.x-0.19*p.y+0.14*p.y*p.y;
    var tree = max(abs(x)-0.006-0.028*p.y,abs(p.y-0.17)-0.17);
    for (var i=0; i<7; i++) {
        let q = spin(p,f32(i)*0.76-0.65+0.08*sin(t+f32(i)));
        let y = abs(q.y+q.x*0.58-3.7*q.x*q.x);
        let leaves = y-0.023*sin(q.x*17.)*(0.76+0.24*cos(q.x*420.));
        tree = min(tree,max(leaves,abs(q.x-0.09)-0.09));
    }
    return 1.-smoothstep(0.,0.002,tree);
}

fn prism_court(id: i32, p: vec2f, t: f32) -> vec3f {
    var c = DARK_SKY;
    switch id {
        case 0: { // Outrun
            let y = p.y-0.196;
            if y>0. { return runway(vec2f(p.x,y),t,mix(VIOLET,CYAN,0.38)); }
            let q = p-vec2f(0.,-0.018+0.016*sin(t*0.41));
            let r = length(q);
            let sun = mix(AMBER,MAGENTA,smoothstep(-0.16,0.15,q.y));
            let slats = smoothstep(-0.04,0.04,cos(q.y*188.-t*1.3)-q.y*5.+0.67);
            c += MAGENTA*(0.31*glow(y,0.24)+0.25*glow(r-0.225,0.09));
            c += sun*slats*(1.-smoothstep(0.222,0.225,r))*0.72;
            c = hills(p-vec2f(0.,0.162-abs(p.x)*0.17),t,BLUE,c);
        }
        case 1: { // Faceted kaleidoscope
            let r = length(p);
            let a = atan2(p.y,p.x)+t*0.18;
            let q = spin(vec2f(cos(a*5.),abs(sin(a*5.)))*r,0.7*sin(t*0.36));
            let petal = abs(q.x*0.46)+abs(q.y-0.216)-0.20;
            let jewel = mix(CYAN,MAGENTA,0.5+0.5*cos(a*10.+t));
            c += jewel*(0.19*glow(petal,0.14)+0.55*tube(petal)+0.37*tube(abs(petal)-0.048));
            c += VIOLET*(0.64*tube(r-0.26-0.14*cos(a*10.))+0.5*glow(r,0.13));
            c += CYAN*0.46*tube(r-0.12-0.032*cos(a*5.-t));
        }
        case 2: { // Laser summit reflected in a lake
            let y = p.y-0.14;
            let water = y>0.;
            let ripple = sin(151.*y+2.6*t+sin(68.*y+t)+p.x*3.);
            let q = vec2f(abs(p.x)+select(0.,ripple*y*0.19,water),-abs(y));
            c += lasers(vec2f(q.x-0.29,q.y),t);
            let peak = q.y+0.28-abs(q.x-0.29)*0.98;
            let ridge = BLUE*(0.16+0.38*glow(sin(peak*98.+t*1.8),0.18));
            c = mix(c,ridge,smoothstep(0.,0.003,peak));
            c += CYAN*(0.84*tube(peak)+0.29*glow(q.y,0.2));
            c += MAGENTA*(tube(peak+0.06)+0.4*glow(y,0.008));
            c *= select(1.,0.48+0.32*ripple,water);
        }
        case 3: { // Electric rain
            c += BLUE*0.21*glow(p.y,0.31);
            for (var i=0; i<3; i++) {
                let f = f32(i);
                let pos = p*vec2f(2.7,5.)+f*2.37;
                let seed = noise_id(floor(pos)+f);
                let q = fract(pos)-0.5+0.2*vec2f(seed-0.5,cos(seed*48.));
                let phase = fract(seed*39.+t*(0.32+seed*0.18));
                let r = length(q);
                let d = r-phase*0.41;
                let hue = mix(CYAN,MAGENTA,seed);
                c += hue*(1.-phase)*(0.64*glow(d,0.014)+0.35*glow(d+0.088,0.021)+
                    0.17*glow(d,0.09));
                c += CYAN*glow(q.x,0.006)*glow(q.y+1.-phase,0.09)*step(0.6,phase)*0.62;
            }
        }
        case 4: { // Laser harp
            let q = spin(p,0.17*sin(t*0.42));
            let a = q.y*6.8+sin(t*0.71)*1.4;
            let amp = 0.41;
            for (var i=0; i<9; i++) {
                let k = f32(i)/8.;
                let line = q.x-amp*sin(a+k*1.5+t*0.47);
                let hue = rainbow(k*0.37+t*0.06);
                c += hue*0.46*(tube(line)+0.63*tube(q.x*2.-line));
            }
            c += VIOLET*(0.13+0.19*glow(q.x,0.18));
        }
        case 5: { // Mixtape
            let q = spin(p-vec2f(0.,0.074),0.055*sin(t*0.57));
            let shell = box_edge(q,vec2f(0.392,0.2));
            let label = box_edge(q+vec2f(0.,0.032),vec2f(0.359,0.131));
            c += VIOLET*(0.23*glow(shell,0.117)+0.59*tube(shell)+0.48*tube(shell+0.016));
            c += MAGENTA*(tube(label)*0.7+0.14*(1.-smoothstep(0.,0.002,label)));
            let reel = vec2f(abs(q.x)-0.214,q.y+0.018);
            let d = length(reel);
            let a = atan2(reel.y,reel.x)-sign(q.x)*t*1.64;
            c += CYAN*(0.74*tube(d-0.067)+0.47*tube(d-0.042)+
                0.62*glow(sin(a*4.),0.22)*glow(d-0.039,0.011));
            if abs(q.x)<0.125 {
                let wave = sin(q.x*96.+t*4.)*sin(q.x*20.-t*2.);
                c += AMBER*tube(q.y+0.018-wave*0.048)*0.65;
            }
            let inset = max(abs(q.x)-0.212-q.y*0.28,abs(q.y-0.16)-0.029);
            c += MAGENTA*0.64*tube(inset);
            if abs(q.x)<0.352 {
                c += rainbow(q.x+t*0.12)*0.52*glow(q.y+0.128,0.009);
            }
            if shell>0. {
                c += lasers(p,t)*0.66;
            }
        }
        case 6: { // Miami afterglow
            let y = p.y-0.122;
            let q = vec2f(p.x,-abs(y)+0.102);
            let ripple = sin(y*317.+p.x*7.+t*2.+1.4*sin(58.*y-t));
            let r = length(q)+select(0.,0.028*ripple,y>0.);
            c += mix(VIOLET,MAGENTA,glow(y,0.21))*glow(y,0.37)*0.52;
            c += AMBER*(0.73*(1.-smoothstep(0.153,0.156,r))+0.3*glow(r-0.15,0.047));
            if y>0. { c = c*(0.56+0.32*ripple)+BLUE*0.21; }
            c += CYAN*0.64*tube(y);
            let tree = vec2f(abs(p.x)-0.384,p.y+0.068);
            c = mix(c,DARK_SKY*0.62,palm(tree,t));
            let shore = y-0.263+0.76*p.x*p.x+0.014*sin(p.x*17.);
            c = mix(c,DARK_SKY+VIOLET*0.11,smoothstep(0.,0.004,shore));
            c += MAGENTA*0.48*tube(shore+0.009+0.006*sin(t*1.3+p.x*28.));
        }
        case 7: { // Mirrorball
            let q = (p-vec2f(0.,0.006))/0.216;
            let r = length(q);
            c += lasers(p,t);
            if r<1. {
                let z = sqrt(max(0.,1.-r*r));
                let tiles = vec2f(atan2(q.x,z)*6.+t*2.2,asin(q.y)*6.);
                let cell = floor(tiles);
                let gap = abs(fract(tiles)-0.5);
                let faceted = 1.-smoothstep(0.38,0.48,max(gap.x,gap.y));
                let hue = rainbow(cell.x*0.036+cell.y*0.047+t*0.13);
                let shine = pow(max(0.,cos(cell.x*1.7+t*3.+sin(cell.y*2.))),6.);
                c = DARK_SKY + hue*faceted*(0.30+0.23*z+0.39*shine);
            } else {
                let tile = p*8.+vec2f(t*0.4,0.);
                let hue = noise_id(floor(tile));
                c += rainbow(hue+t*0.14)*glow(length(fract(tile)-0.5),0.14)*
                    (0.32+0.21*sin(hue*14.+t*3.));
            }
            c += VIOLET*0.7*tube((r-1.)*0.19);
        }
        case 8: { // Rainbow double helix
            let q = spin(p,0.26);
            let a = q.x*9.+t*1.53;
            let amp = 0.17;
            let y = amp*sin(a);
            let hue = rainbow(q.x*0.93-t*0.1);
            c += hue*(0.77*tube(q.y-y)+0.21*glow(q.y-y,0.048));
            c += (1.-hue)*(0.77*tube(q.y+y)+0.21*glow(q.y+y,0.048));
            let bars = glow(sin(q.x*96.),0.13)*(1.-smoothstep(0.,0.003,abs(q.y)-abs(y)));
            c += mix(CYAN,MAGENTA,0.5+0.5*cos(a))*0.3*bars;
            c += BLUE*0.26*glow(q.y,0.26);
        }
        default: { // Rotating arcade tunnel
            let q = spin(p,t*0.21);
            let r = length(q);
            let a = log(max(r,0.01));
            let twist = spin(q,a*0.41+0.2*sin(t*0.71));
            let d = log(max(0.012,max(abs(twist.x),abs(twist.y))));
            let phase = d*2.52-t*0.83;
            let line = fract(phase)-0.5;
            let hue = rainbow(d*0.42+t*0.083);
            let tile = glow(sin(atan2(twist.y,twist.x)*16.),0.15);
            c += hue*(0.16+0.62*glow(line,0.031)+0.33*glow(line-0.117,0.018)+
                tile*0.21)*smoothstep(0.02,0.18,r);
            c += VIOLET*glow(r,0.12);
        }
    }
    return c;
}

// Remap only the scenery. Keep the original peak intensity so bright
// accents never compete with the ball, pickups or incoming shots.
fn neon_palette(c: vec3f, palette: i32) -> vec3f {
    var color: vec3f;
    switch palette {
        case 1: { // Sunset
            color = c.r * AMBER + c.g * MAGENTA + c.b * vec3f(0.6,0.05,0.68);
        }
        case 2: { // Lagoon
            color = c.r * MINT + c.g * CYAN + c.b * vec3f(0.02,0.36,0.75);
        }
        case 3: { // Electric violet
            color = c.r * CYAN + c.g * MAGENTA + c.b * VIOLET;
        }
        case 4: { // Citrus
            color = c.r * vec3f(0.72,1.,0.03) + c.g * AMBER + c.b * vec3f(0.02,0.52,0.48);
        }
        default: { return c; }
    }
    let peak = max(c.r,max(c.g,c.b));
    return color * (peak / max(0.001,max(color.r,max(color.g,color.b))));
}

// Keep the defence line, projectiles and brick faces brighter than the lights.
fn neon(id: i32, uv: vec2f, t: f32) -> vec3f {
    let nova = id<10;
    let p = (uv-vec2f(0.5,0.54))*vec2f(select(864./710.,1200./668.,nova),1.);
    var c = DARK_SKY;
    if nova {
        if uv.y>=588./668. {
            return runway(vec2f(p.x,uv.y-588./668.),t,VIOLET)*0.8;
        }
        c = nova_sky(id,p,t);
        let cell = (p+vec2f(t*0.006,0.))*24.;
        let seed = noise_id(floor(cell));
        let d = length(fract(cell)-0.25-0.5*vec2f(seed,fract(seed*27.)));
        let stars = step(0.61,seed)*glow(d,0.027)*(0.75+0.26*cos(t*2.+seed*99.));
        c += vec3f(0.6,0.78,1.)*stars*(1.-smoothstep(0.11,0.47,length(c)));
    } else {
        c = prism_court(id-10,p,t);
    }
    let gain = mix(0.66,1.,smoothstep(0.22,0.55,uv.y));
    let lit = c*gain;
    // Roll off bright cores while preserving their colour and inner detail.
    let peak = max(lit.r,max(lit.g,lit.b));
    return lit/(1.+0.96*max(0.,peak-0.54));
}
