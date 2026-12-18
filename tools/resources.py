"""Build Pigeon (Horizon) from the two local video sources. Run from the project root."""
import subprocess
from pathlib import Path
from PIL import Image
root=Path(__file__).resolve().parents[1]
a=root/'pigeon_horizon/assets/pigeon_horizon'
Image.new('RGBA',(16,16),'white').save(a/'textures/entity/feather.png')
palette=dict(zip('Xowbgtp',('232641','596785','dde7ee','8da1bf','204457','3ab8a6','bb659d')))
rows=[
'      XXXX','     XwwbbX','    XwwbbboX','    XwbbgggX','   XwbbbgttgX',
'   XbbbbgttgX','  XbbbobbggooX','  XboggobbbboX','  XogttgbbbboX','  XbgttgbboooX',
'  XobggoboppoX','  XobbboopppoX','   XooooppgoX','    XoogggoX','     XXXXXX']
i=Image.new('RGBA',(16,16))
for y,row in enumerate(rows):
    for x,pixel in enumerate(row):
        if pixel in palette:i.putpixel((x,y),tuple(bytes.fromhex(palette[pixel]))+(255,))
i.save(a/'textures/item/pigeon_spawn_egg.png')
def encode(*opts):
    subprocess.run(['ffmpeg','-loglevel','error','-y',*opts],cwd=root,check=True)

def build_sheets():
    # The second half of Memeye's clip includes the complete, unkeyed bird.
    rgb = ['-an','-c:v','rawvideo','-pix_fmt','rgb24','-f','rawvideo']
    encode('-ss','10','-i','qa/memeye.mkv','-vf',
           'fps=50,crop=1188:1344:846:126,scale=594:672:flags=lanczos',*rgb,'qa/pigeon.rgb')
    encode('-i','Singing-Pigeon-720p.mp4','-vf',
           'fps=20,crop=460:736:130:134,scale=320:512:flags=lanczos',*rgb,'qa/guide.rgb')
    tool=root/'qa/cutout.exe'
    subprocess.run(['rustc','--edition','2024','-O','tools/cutout.rs','-o',tool],cwd=root,check=True)
    subprocess.run([tool],cwd=root,check=True)
    pack_sheets()

def pack_sheets():
    # Split only after antialiasing so that the middle row has no seam.
    assert (root/'qa/pigeon.rgba').stat().st_size == 178*504*900*4
    encode('-f','rawvideo','-video_size','504x900','-framerate','20','-pixel_format','rgba',
           '-i','qa/pigeon.rgba','-filter_complex',
           'split=2[a][b];[a]crop=504:450:0:0[t];[b]crop=504:450:0:450[u];[t][u]hstack',
           '-pred','mixed','-start_number','0',a/'textures/entity/solo%d.png')

def build_audio():
    # The source cuts off mid-note. Join the matching phrase in its quiet gap
    # to recover the decay before the repeat, keeping the original pitch.
    encode('-i','Singing-Pigeon-720p.mp4','-filter_complex',
           '[0:a]aresample=44100,asplit=2[main][end];'
           '[main]atrim=end=8.55,asetpts=PTS-STARTPTS[body];'
           '[end]atrim=start=6.08858:end=7.38858,asetpts=PTS-STARTPTS[tail];'
           '[body][tail]acrossfade=d=0.05,volume=0.68,afade=t=in:d=0.04,'
           'afade=t=out:st=9.65:d=0.15,aloop=loop=1:size=432180,atrim=end=19.6[song]',
           '-map','[song]','-ac','1','-ar','44100','-c:a','libvorbis','-q:a','6',a/'sounds/solo.ogg')

if __name__=='__main__':
    build_sheets()
    build_audio()




