# Browser Extension Icons

This directory should contain the extension icons in three sizes:

- `icon16.png` - 16x16 pixels (toolbar)
- `icon48.png` - 48x48 pixels (extension management)
- `icon128.png` - 128x128 pixels (Chrome Web Store)

## Creating Icons

You can create icons using any image editor. The icon should represent speech/audio/microphone.

### Simple Placeholder Icons

For development, you can create simple placeholder icons:

**Using ImageMagick:**

```bash
# 16x16
convert -size 16x16 xc:#2563eb -fill white -pointsize 12 -gravity center -annotate +0+0 "S" icon16.png

# 48x48
convert -size 48x48 xc:#2563eb -fill white -pointsize 32 -gravity center -annotate +0+0 "STT" icon48.png

# 128x128
convert -size 128x128 xc:#2563eb -fill white -pointsize 64 -gravity center -annotate +0+0 "STT" icon128.png
```

**Using Python (PIL):**

```python
from PIL import Image, ImageDraw, ImageFont

def create_icon(size, text):
    img = Image.new('RGB', (size, size), color='#2563eb')
    d = ImageDraw.Draw(img)
    font_size = size // 2
    d.text((size//2, size//2), text, fill='white', anchor='mm')
    return img

create_icon(16, 'S').save('icon16.png')
create_icon(48, 'STT').save('icon48.png')
create_icon(128, 'STT').save('icon128.png')
```

### Design Guidelines

- Use a microphone or speech wave icon
- Keep it simple and recognizable
- Use high contrast for visibility
- Match the professional, minimal aesthetic of HandySTT
- Colors: Blue (#2563eb), White, or Dark theme

### Resources

- [Icons8](https://icons8.com/) - Free icons
- [Flaticon](https://www.flaticon.com/) - Icon sets
- [Figma](https://www.figma.com/) - Design tool

## License

Ensure any icons you use are properly licensed for your use case.
