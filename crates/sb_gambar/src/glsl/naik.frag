uniform sampler2D uA; uniform vec4 uL; in vec2 vU; out vec4 oC;
void main(){ vec3 c=vec3(0.0); for(int i=0;i<4;i++){ vec2 o=vec2(i&1,i>>1)*2.0-1.0; c+=textureLod(uA,vU+o*uL.xy,0.0).rgb; } oC=vec4(c*0.25*uL.z,1.0); }
