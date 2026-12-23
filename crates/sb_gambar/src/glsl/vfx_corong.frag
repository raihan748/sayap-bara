in vec2 vU; in vec3 vR; in vec3 vN; flat in vec4 vC; flat in vec2 vD; out vec4 oC;
void main(){
  float u=vU.x, h=vU.y;
  // garis angin mega mendung: gumpal bertingkat yang melilit; kelipatan u bulat supaya sambungannya tak terlihat
  float gumpal=0.16*abs(sin(u*6.28318*3.0+h*4.0+vD.x*2.0))+0.05*sin(u*6.28318*7.0-h*9.0);
  float k=(h*3.2+u*2.0+gumpal+vD.x*0.37)*3.0, w=fwidth(h*9.6+u*6.0)+0.04;
  float jalur=smoothstep(0.55,0.95,sin(k/3.0*6.28318*0.5+vD.x)*0.5+0.5);
  float garis=smoothstep(0.16+w,0.16-w,abs(fract(k)-0.5))*(0.35+0.65*jalur);
  float muka=abs(dot(normalize(vec3(vN.x,0.0,vN.z)),normalize(vec3(vR.x,0.0,vR.z)+vec3(0.0001))));
  float lunak=smoothstep(0.0,0.45,muka)*smoothstep(0.0,0.07,h)*smoothstep(1.0,0.72,h)*clamp((length(vR)-1.0)/6.0,0.0,1.0);
  float a=clamp((0.16+garis*0.55)*lunak*vC.a,0.0,1.0); if(a<0.004) discard;
  vec3 c=mix(vC.rgb*(0.6+0.3*h),mix(vC.rgb,vec3(1.0,0.97,0.88),0.65),garis);
  oC=vec4(c*a,a*(0.35+0.4*garis));
}
