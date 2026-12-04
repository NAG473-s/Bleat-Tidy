import bevy_pbr::render::{
    forward_io::VertexOutput,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

// Wind scours long shallow ribs across the whole field in garden coordinates.
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    var pbr = pbr_input_from_standard_material(in, front);
    let p = in.world_position.xz;
    let swell = .57 * p.y + .21 * p.x + .58 * sin(.78 * p.x + .31 * p.y);
    let crest = .5 + .5 * sin(swell + .32 * sin(p.y * 1.45));
    let fine = p.y * 4.65 + p.x * .87 + 1.10 * sin(p.x * 1.25 + .55 * p.y);
    let streak = pow(.5 + .5 * cos(fine), 7.0) * smoothstep(.08, .95, sin(p.x * 1.24 - .38 * p.y));
    let tint = mix(vec3<f32>(.77,.86,.97), vec3<f32>(1.02,1.01,.99), crest);
    pbr.material.base_color = vec4<f32>(pbr.material.base_color.rgb * (tint + streak * .040), 1.0);
    pbr.N = normalize(pbr.N + vec3<f32>(.015 * sin(p.x + swell), 0.0, .046 * cos(swell)));
    return main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
}
