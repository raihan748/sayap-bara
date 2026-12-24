// Empat petak menjadi empat kanal.
uniform sampler2D uA; in vec2 vU; out vec4 oC;
float t(ivec2 o){ return texelFetch(uA,ivec2(gl_FragCoord.xy)+o*(textureSize(uA,0)/2),0).r; }
void main(){ oC=vec4(t(ivec2(0)),t(ivec2(1,0)),t(ivec2(0,1)),t(ivec2(1,1))); }
