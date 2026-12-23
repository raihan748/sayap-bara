in vec2 vU; flat in vec4 vJ; in float vA; in vec3 vR; out vec4 oC;
uniform vec4 uTerang; // tanpa bloom: tambahan nyala kertas, pengali pendar
// Keluaran sudah dikalikan alfa; alfanya sekaligus kekuatan bloom.
void main(){
  float r=length(vU); if(r>1.0) discard; float tepi=smoothstep(1.0,0.55,r);
  if(vJ.x>0.5){ float k=exp(-r*r*11.0)+exp(-r*r*70.0); vec3 c=mix(vec3(1.0,0.62,0.18),vec3(1.0,0.93,0.62),exp(-r*r*40.0)); k*=vA*tepi; oC=vec4(c*min(k,1.0),min(k*0.8,1.0)); return; }
  // kertas pelita: menyempit di bawah, membulat di atas, apinya di mulut bawah
  vec2 p=vU*4.0; float y=p.y, lebar=mix(0.50,0.80,smoothstep(-1.0,0.35,y))*sqrt(clamp(1.0-pow(max(y-0.25,0.0)/0.85,2.0),0.0,1.0)), w=max(fwidth(p.x),0.02);
  float badan=smoothstep(lebar+w,lebar-w,abs(p.x))*smoothstep(-1.0-w,-1.0+w,y)*smoothstep(1.10+w,1.10-w,y);
  float api=exp(-dot((p-vec2(0.0,-0.75))*vec2(1.15,0.72),(p-vec2(0.0,-0.75))*vec2(1.15,0.72))*1.5)*vJ.w; api=min(api+uTerang.x*(1.0-0.45*smoothstep(-0.6,1.1,y)),1.0);
  float rusuk=1.0-0.16*smoothstep(0.32,0.5,abs(fract(p.x/max(lebar,0.1)*1.5)-0.5))*badan;
  vec3 kertas=vJ.y>0.5?mix(vec3(0.10,0.26,0.72),vec3(0.80,0.95,1.0),api):mix(vec3(0.86,0.30,0.06),vec3(1.0,0.90,0.60),api);
  vec3 sinar=vJ.y>0.5?vec3(0.30,0.55,1.0):vec3(1.0,0.50,0.14);
  float halo=(exp(-dot(p,p)*0.55)*0.55+exp(-dot(p,p)*0.16)*0.22)*vJ.w*tepi*uTerang.y;
  float d=length(vR), udara=exp(-d*uPijar.w*0.10); vec3 c=kabut(kertas*rusuk,vR*0.45);
  float a=badan*vA; oC=vec4(c*a+sinar*halo*vA*(1.0-a)*udara,clamp(a*0.85+halo*vA*0.45,0.0,1.0));
}
