// Decode our RGBA APNGs with Node's built-in zlib. No image package or ffmpeg needed.
// Usage: node docs/verify-animation.cjs <animation.png> <review folder>
const fs=require('node:fs'),zlib=require('node:zlib'),path=require('node:path');
const [input,out]=process.argv.slice(2);fs.mkdirSync(out,{recursive:true});
const file=fs.readFileSync(input);let ihdr,control,data=[],canvas,count=0,declared=0;
const crcTable=Array.from({length:256},(_,i)=>{for(let k=0;k<8;k++)i=i&1?0xedb88320^(i>>>1):i>>>1;return i>>>0;});
const crc=b=>{let n=0xffffffff;for(const x of b)n=crcTable[(n^x)&255]^(n>>>8);return (n^0xffffffff)>>>0;};
function chunk(type,bytes){const t=Buffer.from(type),len=Buffer.alloc(4),sum=Buffer.alloc(4);len.writeUInt32BE(bytes.length);sum.writeUInt32BE(crc(Buffer.concat([t,bytes])));return Buffer.concat([len,t,bytes,sum]);}
const paeth=(a,b,c)=>{let p=a+b-c,pa=Math.abs(p-a),pb=Math.abs(p-b),pc=Math.abs(p-c);return pa<=pb&&pa<=pc?a:pb<=pc?b:c;};
function finish(){
 if(!control)return;
 const {w,h,x,y}=control,W=ihdr.readUInt32BE(0),H=ihdr.readUInt32BE(4);
 if(x+w>W||y+h>H)throw Error('Frame exceeds canvas');
 const raw=zlib.inflateSync(Buffer.concat(data)),decoded=Buffer.alloc(w*h*4),stride=w*4;
 if(raw.length!==(stride+1)*h)throw Error('Invalid frame data size');
 for(let row=0;row<h;row++){
  const f=raw[row*(stride+1)];if(f>4)throw Error('Invalid PNG filter');
  for(let col=0;col<stride;col++){
   const i=row*stride+col,a=col>=4?decoded[i-4]:0,b=row?decoded[i-stride]:0,c=row&&col>=4?decoded[i-stride-4]:0;
   const predictor=[0,a,b,Math.floor((a+b)/2),paeth(a,b,c)][f];decoded[i]=(raw[row*(stride+1)+col+1]+predictor)&255;
  }
  decoded.copy(canvas,((y+row)*W+x)*4,row*stride,(row+1)*stride);
 }
 if([0,1,2,3,4,6,10,18,28,30,32,36,52,54,56,60,76,78,80,84,92,94,96,100,108,110,113,119].includes(count)){
  const scan=Buffer.alloc((W*4+1)*H);for(let r=0;r<H;r++)canvas.copy(scan,r*(W*4+1)+1,r*W*4,(r+1)*W*4);
  fs.writeFileSync(path.join(out,`frame-${String(count).padStart(3,'0')}.png`),Buffer.concat([file.subarray(0,8),chunk('IHDR',ihdr),chunk('IDAT',zlib.deflateSync(scan)),chunk('IEND',Buffer.alloc(0))]));
 }
 count++;data=[];
}
for(let pos=8;pos<file.length;){
 const len=file.readUInt32BE(pos),type=file.toString('ascii',pos+4,pos+8),bytes=file.subarray(pos+8,pos+8+len);
 if(crc(file.subarray(pos+4,pos+8+len))!==file.readUInt32BE(pos+8+len))throw Error('CRC mismatch: '+type);
 if(type==='IHDR'){ihdr=bytes;if(bytes[8]!==8||bytes[9]!==6)throw Error('Expected RGBA8');canvas=Buffer.alloc(bytes.readUInt32BE(0)*bytes.readUInt32BE(4)*4);}
 if(type==='acTL')declared=bytes.readUInt32BE(0);
 if(type==='fcTL'){finish();control={w:bytes.readUInt32BE(4),h:bytes.readUInt32BE(8),x:bytes.readUInt32BE(12),y:bytes.readUInt32BE(16)};if(bytes[24]!==0||bytes[25]!==0)throw Error('Expected Source blend / None disposal');}
 if(type==='IDAT')data.push(bytes);
 if(type==='fdAT')data.push(bytes.subarray(4));
 if(type==='IEND')finish();pos+=len+12;
}
if(count!==declared)throw Error(`Frame count ${count} != ${declared}`);
console.log(`${input}: ${count} frames, all CRCs and zlib streams valid`);
