// The cloud lives in playfield coordinates, so each eye sees the same billows.
fn puff_seed(p:vec2f)->f32 {
    let q=fract(p*vec2f(.1031,.11369));
    let v=q+dot(q,q.yx+19.19);
    return fract(v.x*v.y);
}
fn puff_noise(p:vec2f)->f32 {
    let i=floor(p);
    let f=fract(p);
    let u=f*f*(3.-2.*f);
    return mix(mix(puff_seed(i),puff_seed(i+vec2f(1,0)),u.x),
               mix(puff_seed(i+vec2f(0,1)),puff_seed(i+vec2f(1)),u.x),u.y);
}
struct Puff {
    color:vec3f,
    density:f32,
    cleared:bool,
}
fn puff(p:vec2f,t:f32)->Puff {
    // Burst outward, then drift upward and break into smaller wisps.
    let spread=1.-(1.-t)*(1.-t);
    let q=(p-vec2f(600,400))/vec2f(600,400);
    let r=length(q+vec2f(0.,t*t*.28));
    if r>2.15 {return Puff(vec3f(0.),0.,t>.5);}
    let uv=(q*vec2f(1.5,1.)+vec2f(.12*t,.85*t*t))/(.56+spread);
    let swirl=vec2f(puff_noise(uv*3.+t),puff_noise(uv*3.-t+7.));
    let v=uv*5.8+swirl*1.18;
    let rot=mat2x2f(.8,.6,-.6,.8);
    let n=.5*puff_noise(v)+.27*puff_noise(rot*v*2.1-t)+
          .15*puff_noise(rot*rot*v*4.3+t)+.08*puff_noise(rot*v*9.1);
    let front=2.24*spread-r+(n-.5)*.92;
    let cover=smoothstep(-.24,.06,front)*smoothstep(0.,.16,t);
    let thin=smoothstep(.38,.96,t+.48*(.5-n)+.09*r);
    let density=cover*(1.-thin)*(1.-smoothstep(1.45,2.15,r));
    let rim=1.-smoothstep(.0,.38,abs(front-.15));
    let shade=clamp(.12+n*.91-.15*q.y+.14*rim,0.,1.);
    let color=mix(vec3f(.18,.14,.34),vec3f(.83,.91,1.),smoothstep(.23,.88,shade))
              +vec3f(.08,.035,.0)*rim;
    return Puff(color,density,(front>.1 && t>.16) || t>.62);
}

// Premultiplied overlay for the flat desktop and headset mirror.
fn screen_smoke(p:vec2f,fx:vec2f)->vec4f {
    if fx.x<=0. {return vec4f(0.,0.,0.,fx.y);}
    let cloud=puff(p,fx.x);
    let night=vec3f(.045,.036,.115);
    let base=select(vec4f(0.),vec4f(night,1.),cloud.cleared);
    let layer=mix(base,vec4f(cloud.color,1.),cloud.density);
    return mix(layer,vec4f(0.,0.,0.,1.),fx.y);
}
