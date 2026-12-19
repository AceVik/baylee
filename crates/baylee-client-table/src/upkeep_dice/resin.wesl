// Polished cast resin, illuminated in the same display-linear space as the
// unlit table. A warm tall window and a cool strip move with the eye.
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;

struct Finish {
    resin:vec4<f32>,
    enamel:vec4<f32>,
    contact:vec4<f32>,
    axes_xy:vec4<f32>,
    axis_z_cast:vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> paint:Finish;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var marks:texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var linear_filter:sampler;

fn shadow(uv:vec2<f32>)->vec4<f32>{
    let s=paint.contact;
    let a=paint.axes_xy.xy;
    let b=paint.axes_xy.zw;
    let c=paint.axis_z_cast.xy;
    let offset=0.5*paint.axis_z_cast.zw;
    let p=(uv-0.5)*s.z;
    // Support of the convex hull of +/-a, +/-b, +/-c in steps of 15 degrees.
    // The opposite half of the silhouette follows by central symmetry.
    var n=vec2<f32>(1.0,0.0);
    var edge=-2.0;
    for (var i=0; i<12; i+=1) {
        let span=max(abs(dot(a,n)),max(abs(dot(b,n)),abs(dot(c,n))));
        edge=max(edge,abs(dot(p-offset,n))-span);
        n=0.9659258*n+0.2588190*vec2<f32>(-n.y,n.x);
    }
    let blur=0.21+0.40*s.y;
    let shade=0.83*(1.0-smoothstep(-blur,blur,edge-0.06))/(1.0+0.55*s.y);
    let ground=(p+offset)/(1.0+0.28*s.y);
    let ambient=0.87*exp(-dot(ground,ground)*1.32)/(1.0+1.6*s.y);
    return vec4<f32>(0.0004,0.0006,0.0014,s.x*(shade+ambient*(1.0-shade)));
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
    // The opposite walls occlude the cut when the face is edge-on.
    let ink=smoothstep(-width,width,min(d,low)+0.001)*smoothstep(0.055,0.22,facing);
    let depth=-0.013*fall/max(uv_per_unit,0.001);
    let grad=(s*dpdx(depth)+t*dpdy(depth))*inv;
    let bary=vec3<f32>(in.uv_b,1.0-in.uv_b.x-in.uv_b.y);
    let edge=min(bary.x,min(bary.y,bary.z));
    let plane=step(-0.02,edge);
    let border=max(0.0,edge);
    let crown=(0.010*dot(bary,bary)+0.005*exp(-border*36.0))*plane;
    let slope=(s*dpdx(crown)+t*dpdy(crown))*inv;
    let coat=normalize(normal+slope/max(length(slope),0.00001)*min(0.24,0.032+0.20*exp(-border*30.0))*plane);
    let n=normalize(coat-grad);
    let rim=exp(-abs(d)*96.0);
    let pigment=mix(paint.resin.rgb,paint.enamel.rgb,ink);
    let key=normalize(vec3<f32>(-0.58,1.0,-0.67));
    let lift=0.5+0.5*dot(n,key);
    let cool=vec3<f32>(0.65,0.78,1.0);
    let warm=vec3<f32>(1.0,0.87,0.66);
    let irradiance=vec3<f32>(0.09)+cool*(0.15+0.17*n.y)+warm*0.68*lift*lift;
    let diffuse=pigment*irradiance*(1.0-0.48*rim-0.085*fall);
    let r=reflect(-eye,n);
    let dark=1.0-smoothstep(0.03,0.38,paint.resin.g);
    let glaze=0.042+mix(0.32,0.10,dark)*pow(1.0-facing,4.0);
    let window=softbox(r,vec3<f32>(-0.70,0.74,-0.6),vec2<f32>(0.23,0.64));
    let strip=softbox(r,vec3<f32>(0.86,0.46,0.21),vec2<f32>(0.37,0.15));
    let skylight=softbox(r,vec3<f32>(-0.25,0.86,-0.52),vec2<f32>(0.30,0.49));
    let reflected=cool*(0.06+0.18*max(r.y,0.0)+9.0*window+2.55*skylight)
        +warm*(6.0*strip+4.0*pow(max(dot(r,key),0.0),36.0));
    // Only the reflected lights catch the fillets. A continuous rim on
    // black resin would look like white paint around each triangular face.
    let tint=mix(vec3<f32>(1.0),vec3<f32>(0.24,0.36,0.52),dark);
    let spec=glaze*reflected*tint*(1.0-0.76*fall)/(1.0+1.4*length(fwidth(normal)));
    return vec4<f32>(diffuse+spec/(vec3<f32>(1.0)+spec),1.0);
}
