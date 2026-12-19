// Polished cast resin, illuminated in the same display-linear space as the
// unlit table. A warm tall window and a cool strip move with the eye.
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;

struct Finish {
    resin:vec4<f32>,
    enamel:vec4<f32>,
    contact:vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> paint:Finish;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var marks:texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var linear_filter:sampler;

fn shadow(uv:vec2<f32>)->vec4<f32>{
    let d=length((uv-0.5)*2.0);
    let s=paint.contact;
    let soft=0.46*exp(-d*d*mix(7.5,4.0,s.y));
    let hard=0.66*(1.0-smoothstep(0.19,0.42,d))*(1.0-s.y);
    let r=0.48+0.38*s.z;
    let ripple=abs(d-r);
    let light=(0.52*exp(-ripple*94.0)+0.13*exp(-ripple*16.0))*s.z*(1.0-s.z)*4.0;
    let alpha=max(light,min(0.86,soft+hard)*s.x);
    return vec4<f32>(mix(vec3<f32>(0.002,0.003,0.009),vec3<f32>(0.98,0.68,0.27),light/max(alpha,0.0001)),alpha);
}

fn distance_at(p:vec2<f32>)->f32{
    let cell=floor(p.x/8.0);
    let q=vec2<f32>(p.x-cell*8.0-3.5,p.y);
    let local=clamp(q,vec2<f32>(0.005),vec2<f32>(0.995));
    let coord=vec2<f32>((cell+local.x)/8.0,local.y);
    return (textureSampleLevel(marks,linear_filter,coord,0.0).r-0.5)*0.083;
}

fn softbox(r:vec3<f32>,axis:vec3<f32>,shape:vec2<f32>)->f32{
    let centre=normalize(axis);
    let u=normalize(cross(centre,vec3<f32>(0.0,1.0,0.0)));
    let v=cross(u,centre);
    let flat=abs(vec2<f32>(dot(u,r),dot(v,r)))/shape;
    let edge=max(flat.x,flat.y);
    return (1.0-smoothstep(0.55,1.4,edge))*max(0.0,dot(r,centre));
}

@fragment
fn fragment(in:VertexOutput)->@location(0) vec4<f32>{
    if paint.contact.w>0.5 { return shadow(in.uv); }
    let pos=in.world_position.xyz;
    let normal=normalize(in.world_normal);
    let eye=normalize(view.world_position-pos);
    let facing=clamp(dot(normal,eye),0.0,1.0);
    let dx=dpdx(pos);
    let dy=dpdy(pos);
    let s=cross(dy,normal);
    let t=cross(normal,dx);
    let det=dot(dx,s);
    let inv=select(-1.0,1.0,det>=0.0)/max(abs(det),0.000000001);
    let du=dpdx(in.uv);
    let dv=dpdy(in.uv);
    let uv_per_unit=sqrt(abs(du.x*dv.y-du.y*dv.x)*abs(inv));
    let width=clamp(0.46*max(length(du),length(dv)),0.0015,0.036);

    // Ink is BELOW the face. The near lip hides part of the coloured floor
    // at shallow angles. Use the surface gradient of a negative height field
    // to light the inside of the bevel without a tangent stream on the mesh.
    let d=distance_at(in.uv);
    let fall=smoothstep(-0.006,0.012,d);
    let travel=clamp(0.006*fall/max(facing,0.18),0.0,0.026);
    let offset=(du*dot(eye,s)+dv*dot(eye,t))*(inv*travel/max(uv_per_unit,0.001));
    let low=distance_at(in.uv-offset);
    let ink=smoothstep(-width,width,min(d,low)+0.001);
    let depth=-0.008*fall/max(uv_per_unit,0.001);
    let grad=(s*dpdx(depth)+t*dpdy(depth))*inv;
    let n=normalize(normal-grad);
    let rim=exp(-abs(d)*115.0);
    let pigment=mix(paint.resin.rgb,paint.enamel.rgb,ink);
    let key=normalize(vec3<f32>(-0.49,0.87,0.38));
    let lift=0.5+0.5*dot(n,key);
    let cool=vec3<f32>(0.65,0.78,1.0);
    let warm=vec3<f32>(1.0,0.87,0.66);
    let irradiance=vec3<f32>(0.09)+cool*(0.15+0.17*n.y)+warm*0.68*lift*lift;
    let diffuse=pigment*irradiance*(1.0-0.34*rim-0.075*fall);
    let r=reflect(-eye,n);
    let glaze=0.04+0.73*pow(max(1.0-facing,0.0),4.0);
    let window=softbox(r,vec3<f32>(-0.72,0.74,-0.6),vec2<f32>(0.13,0.54));
    let strip=softbox(r,vec3<f32>(0.86,0.46,0.21),vec2<f32>(0.36,0.069));
    let reflected=cool*(0.09+0.36*max(r.y,0.0)+9.0*window)
        +warm*(8.0*strip+4.0*pow(max(dot(r,key),0.0),42.0));
    let spec=glaze*reflected*(1.0-0.76*fall);
    let sheen=cool*pow(1.0-facing,3.0)*0.21;
    return vec4<f32>(diffuse+spec/(vec3<f32>(1.0)+spec)+sheen,1.0);
}
