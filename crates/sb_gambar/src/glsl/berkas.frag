uniform sampler2D uA; uniform vec4 uM; in vec2 vU; out vec4 oC;
void main(){
  if(uM.z<0.01){ oC=vec4(0.0); return; }
  vec2 d=(uM.xy-vU)/18.0; float g=fract(sin(dot(gl_FragCoord.xy,vec2(12.9898,78.233)))*43758.5); vec2 p=vU+d*g; vec3 c=vec3(0.0); float w=1.0;
  for(int i=0;i<18;i++){ c+=textureLod(uA,p,0.0).rgb*w; p+=d; w*=0.94; }
  oC=vec4(c*uM.z*0.11,1.0);
}
