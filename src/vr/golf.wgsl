struct View {
    rotation: vec4f,
    eye: vec4f,
    slopes: vec4f,
    sky: vec4f,
}
@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var board: texture_2d<f32>;
struct Out {
    @builtin(position) position: vec4f,
    @location(0) color: vec3f,
    @location(1) range: f32,
    @location(2) uv: vec2f,
}
@vertex fn vs(@location(0) p:vec3f,@location(1) color:vec3f)->Out{
    let q=view.rotation;
    let delta=vec3f(p.x,p.z,-p.y)-view.eye.xyz;
    let camera=delta+2.*cross(q.xyz,cross(q.xyz,delta)-q.w*delta);
    let depth=-camera.z;
    let lo=view.slopes.xw;
    let hi=view.slopes.yz;
    let xy=(2.*camera.xy-depth*(hi+lo))/(hi-lo);
    return Out(vec4f(xy,depth-.035,depth),color,depth,color.yz);
}
@fragment fn fs(v:Out)->@location(0) vec4f{
    var color=v.color;
    if color.x<0. {
        color=textureLoad(board,vec2i(v.uv*vec2f(textureDimensions(board))),0).rgb;
    }
    color=mix(color,view.sky.xyz,smoothstep(9.,60.,v.range)*.79)*view.eye.w;
    if view.sky.w>0. {color=pow(color,vec3f(2.2));}
    return vec4f(color,1.);
}
