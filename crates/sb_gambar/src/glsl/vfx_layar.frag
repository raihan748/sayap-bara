uniform float uRagam; // 0 tirai, 1 latar kelir, 2 siluet
uniform vec4 uW;      // tirai: warna dikalikan alfa; kelir: alfa = kuat
out vec4 oC;
void main(){
  if(uRagam<0.5){ oC=uW; return; }
  vec2 u=gl_FragCoord.xy*uLayar.zw; float t=uKam.w, asp=uLayar.x*uLayar.w;
  vec2 p=(u-vec2(0.5,0.62))*vec2(asp,1.0);
  float denyut=1.0+0.05*sin(t*7.3)+0.04*sin(t*11.9+1.3);
  float lampu=exp(-dot(p,p)*3.2/denyut), inti=exp(-dot(p,p)*90.0);
  // tepi bergerigi seperti pinggiran gunungan
  float x=u.x*asp*16.0, y=u.y*16.0;
  float jx=min(u.x,1.0-u.x)*asp, jy=min(u.y,1.0-u.y);
  float tepiX=0.045+0.028*abs(fract(y)-0.5)*2.0, tepiY=0.045+0.028*abs(fract(x)-0.5)*2.0;
  float aa=uLayar.w*1.5;
  float bingkai=max(smoothstep(tepiX+aa,tepiX-aa,jx),smoothstep(tepiY+aa,tepiY-aa,jy));
  vec3 c;
  if(uRagam<1.5){
    float serat=fract(sin(dot(floor(gl_FragCoord.xy*0.5),vec2(12.9898,78.233)))*43758.5453);
    c=mix(vec3(0.52,0.30,0.11),vec3(0.96,0.80,0.47),lampu)+vec3(0.10,0.09,0.06)*inti*denyut+(serat-0.5)*0.035;
  } else {
    c=mix(vec3(0.055,0.025,0.02),vec3(0.20,0.09,0.035),lampu*0.7);
  }
  c=mix(c,vec3(0.09,0.035,0.025),bingkai);
  float a=uW.a*(uRagam<1.5?1.0:0.95); oC=vec4(c*a,a);
}
