// Kertas minyak yang diterangi apinya dari dalam. Keluaran sudah dikalikan alfa; alfanya sekaligus kekuatan bloom.
in vec3 vL; in vec3 vN; in vec4 vC; in vec3 vR; in float vP; flat in vec4 vJ; out vec4 oC;
uniform vec4 uTerang; // tanpa bloom: tambahan nyala kertas
void main(){
  vec3 n=normalize(vN), rd=normalize(vR); float muka=abs(dot(n,rd));
  // makin dekat ke api makin terang; kertas yang dilihat menyamping lebih tebal dilewati cahaya
  vec3 k=(vL-vec3(0.0,-0.72,0.0))*vec3(1.15,0.72,1.15); float api=exp(-dot(k,k)*1.25)*vJ.w*mix(0.62,1.0,muka);
  api=min(max(api,vP*vJ.w)+uTerang.x*(1.0-0.45*smoothstep(-0.6,1.1,vL.y)),1.0);
  vec3 gelap=vJ.y>0.5?vec3(0.10,0.26,0.72):vec3(0.86,0.32,0.07), terang=vJ.y>0.5?vec3(0.80,0.95,1.0):vec3(1.0,0.91,0.62);
  // motifnya menahan cahaya; pada pelita biru ronanya ikut membiru
  vec3 motif=sqrt(vC.rgb); if(vJ.y>0.5) motif=mix(vec3(motif.g),vec3(1.0),0.35);
  vec3 c=mix(gelap,terang,api)*mix(motif,vec3(1.0),api*0.30+vP*0.5)*mix(0.82,1.0,vC.a);
  c+=motif*uWarna.rgb*max(dot(n,uCahaya.xyz),0.0)*0.10*(1.0-vP);
  c=kabut(c,vR*0.45); float a=vJ.x; oC=vec4(c*a,a*mix(0.55,0.92,max(api,vP)));
}
