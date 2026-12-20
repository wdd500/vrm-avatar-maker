// The editor's own language setting: English or Simplified Chinese.
//
// The choice is saved in localStorage, and a `?lang=` in the address wins over
// it: the desktop shell serves the page from a random local port, so its origin
// - and that origin's storage - changes every run; the shell passes the saved
// language in the URL instead. It is applied to the editor's own DOM at startup
// and re-applied live when it changes, and reported back to the shell so the
// window title follows.
// Only text, titles and placeholders change; layout, assets and the avatar
// logic are untouched. Default: Chinese (the shell's default locale); EN is
// one click away, top right of the panel.

const STORE = "vrm-lang";

let current = (() => {
  try {
    const v = new URLSearchParams(location.search).get("lang");
    if (v === "en" || v === "zh") return v;
  } catch {}
  try {
    const v = localStorage.getItem(STORE);
    if (v === "en" || v === "zh") return v;
  } catch {}
  return "zh";
})();

// UI strings: key -> [English, Chinese]. The English column is exactly what
// index.html and editor.js show untranslated, so switching to EN restores the
// original wording everywhere.
const UI = {
  "ui.title": ["VRM Avatar Maker", "VRM 化身工坊"],
  // Quick actions
  "quick.surprise": ["Surprise me", "随机生成"],
  "quick.surprise.title": ["A random person in one of the ready-made outfits", "从现成形象中随机抽一个人"],
  "quick.share": ["Copy link", "复制链接"],
  "quick.share.title": ["A link that opens this avatar in the maker", "打开链接即可回到这个形象"],
  "quick.photo": ["From a photo", "从照片生成"],
  "quick.photo.title": ["Face shape, skin tone, eye and hair color from your camera or photos of a face. Nothing is uploaded.", "用摄像头或人脸照片确定脸型、肤色、瞳色和发色。不会上传任何东西。"],
  // Sections
  "sec.start": ["Start from a ready-made avatar", "从现成形象开始"],
  "sec.body": ["Body", "身体"],
  "body.gender": ["Female – Male", "女性 – 男性"],
  "body.age": ["Age", "年龄"],
  "body.muscle": ["Muscle", "肌肉"],
  "body.weight": ["Weight", "体重"],
  "body.features": ["Facial features", "五官特征"],
  "body.african": ["African", "非洲"],
  "body.asian": ["Asian", "亚洲"],
  "body.european": ["European", "欧洲"],
  "sec.skin": ["Skin and eyes", "皮肤与眼睛"],
  "skin.tone": ["Skin tone", "肤色深浅"],
  "skin.color": ["Skin color", "肤色"],
  "skin.eyes": ["Eye color", "虹膜颜色"],
  "sec.hair": ["Hair", "发型"],
  "hair.color": ["Color", "颜色"],
  "hair.style": ["Style", "款式"],
  "sec.face": ["Face shape", "脸型"],
  "face.reset": ["Reset face shape", "重置脸型"],
  "sec.brows": ["Beard, glasses, eyebrows", "胡须、眼镜、眉毛"],
  "brows.moustache": ["Moustache", "八字胡"],
  "brows.beard": ["Beard", "胡须"],
  "brows.glasses": ["Glasses and masks", "眼镜与面具"],
  "brows.eyebrows": ["Eyebrows", "眉毛"],
  "brows.height": ["Height", "高低"],
  "sec.hat": ["Hat", "帽子"],
  "sec.makeup": ["Makeup", "妆容"],
  "makeup.eyeshadow": ["Eye shadow", "眼影"],
  "makeup.lips": ["Lips", "唇色"],
  "makeup.nails": ["Nails", "指甲"],
  "sec.clothes": ["Clothes", "服装"],
  "clothes.outfit": ["Outfit", "套装"],
  "clothes.top": ["Top", "上衣"],
  "clothes.bottom": ["Bottom", "下装"],
  "clothes.shoes": ["Shoes", "鞋子"],
  "sec.expr": ["Expressions", "表情"],
  "expr.neutral": ["Neutral", "自然"],
  "expr.live": ["Blink and talk", "眨眼与说话"],
  // Bar and links
  "bar.name": ["Avatar name", "化身名字"],
  "bar.download": ["Download VRM", "下载 VRM"],
  "bar.open": ["Open VRM…", "打开 VRM…"],
  "bar.glb": ["Download as GLB (for Blender, game engines)", "下载 GLB（用于 Blender、游戏引擎）"],
  "glb.panel": ["Download as GLB", "下载 GLB"],
  "glb.title": ["The same avatar as plain glTF, for Blender, game engines and 3D viewers that don't read VRM", "同一形象的普通 glTF，适用于不读 VRM 的 Blender、游戏引擎和 3D 查看器"],
  "fixlink": ["Avatar from elsewhere too big? Fix my VRM", "别处的 VRM 太大？修复我的 VRM"],
  // View controls
  "view.loading": ["Loading…", "加载中…"],
  "cam.seated": ["Seated", "坐姿"],
  "cam.standing": ["Standing", "站姿"],
  "cam.preview": ["Preview", "预览"],
  "cam.preview.title": ["See the downloaded avatar moving: hair physics, eyes that follow you, blinking", "预览下载后的动态：头发物理、眼神跟随、眨眼"],
  "cam.face": ["Face", "脸部"],
  "cam.body": ["Body", "身体"],
  // Photo dialog
  "photo.title": ["From a photo", "从照片生成"],
  "photo.pick": ["Choose photos…", "选择照片…"],
  "photo.camera": ["Use the camera", "使用摄像头"],
  "photo.take": ["Take now", "立即拍摄"],
  "photo.undo": ["Undo", "撤销"],
  "photo.done": ["Done", "完成"],
  "photo.cancel": ["Cancel", "取消"],
  "photo.start": ["Start", "开始"],
  "photo.hint": ["Best: a neutral face, even light, no glasses. Set Female–Male and age first. Nothing is uploaded: the face is measured here in your browser.", "最好：表情自然、光线均匀、不戴眼镜。先设好女性–男性和年龄。不会上传：人脸在浏览器本地测量。"],
  "photo.intro": ["Take three quick shots with the camera (straight on, then turned a little each way), or choose one or more photos of the same face.", "用摄像头快速拍三张（正面，然后左右各转一点），或选择同一张脸的一张或多张照片。"],
  "photo.loadFace": ["Loading the face finder (about 17 MB the first time)…", "正在加载人脸定位（首次约 17 MB）…"],
  "photo.finding": ["Finding the face…", "正在寻找人脸…"],
  "photo.noFace": ["No face found. Try a photo looking straight at the camera, in good light.", "没有找到人脸。请换一张正面、光线好的照片。"],
  "photo.angleAll": ["Finding the head's angle in each photo…", "正在确定每张照片里头的角度…"],
  "photo.angleOne": ["Finding the head's angle…", "正在确定头的角度…"],
  "photo.matching": ["Matching the face shape (round {round} of 3)…", "正在匹配脸型（第 {round}/3 轮）…"],
  "photo.noMeasure": ["Couldn't measure our own face", "无法测量我们的脸"],
  "photo.doneMsg": ["Done (this is a beta). Face shape, ancestry mix, skin tone, eye and hair color now follow the photo{s} ({notes}). Hair style and clothes are yours to pick. It's a resemblance, not a likeness: adjust anything you like.", "完成（测试功能）。脸型、血统比例、肤色、瞳色和发色已跟随照片{s}（{notes}）。发型和服装由你挑选。像，而不是完全一样：任何地方都可以再调。"],
  "photo.noteNoHair": ["no hair on top, so none on the avatar", "头顶无发，化身也不留发"],
  "photo.noteHairAsIs": ["hair color left as it was (none found above the forehead)", "发色保持原样（额前未检测到头发）"],
  "photo.noteNoFaceIn": ["no face found in {n} of the photos", "{n} 张照片中没有人脸"],
  // Camera steps
  "cam.errNoMedia": ["This browser can't use the camera here (it needs a secure page: https, or localhost). Choose photos instead.", "此浏览器在此处无法使用摄像头（需要 https 或 localhost 安全页面）。请改为选择照片。"],
  "cam.waiting": ["Waiting for the camera…", "等待摄像头…"],
  "cam.errNoCam": ["No camera, or it wasn't allowed. Choose photos instead.", "没有摄像头或未获授权。请改为选择照片。"],
  "cam.getReady": ["Getting ready…", "准备中…"],
  "cam.getReadySub": ["Loading the face finder (about 17 MB the first time)", "正在加载人脸定位（首次约 17 MB）"],
  "cam.three": ["Three photos: straight on, then turned a little each way", "三张照片：正面，然后左右各转一点"],
  "cam.threeSub": ["Keep your eyes on the camera, and a neutral face. Press Start when ready.", "眼睛看着摄像头，表情自然。准备好后按开始。"],
  "cam.step1": ["Straight", "正面"],
  "cam.step2": ["Turned", "侧转"],
  "cam.step3": ["Other way", "另一侧"],
  "cam.shot1": ["Look straight into the camera", "直视摄像头"],
  "cam.shot1h": ["Turn to face the camera", "转回来面对摄像头"],
  "cam.shot2": ["Turn your head a little to one side, eyes still on the camera", "头向一侧转一点，眼睛仍看摄像头"],
  "cam.shot3": ["Now a little to the other side, eyes still on the camera", "再向另一侧转一点，眼睛仍看摄像头"],
  "cam.hintMore": ["A bit more", "再转一点"],
  "cam.hintFar": ["Not quite so far", "转得有点多"],
  "cam.hintOther": ["The other side", "换另一侧"],
  "cam.seeFace": ["Can't see your face", "看不到你的脸"],
  "cam.hold": ["Hold it there", "保持不动"],
  "cam.taken": ["✓ Photo {n} of 3 taken", "✓ 已拍第 {n}/3 张"],
  "cam.next": ["Next one coming up…", "下一张马上开始…"],
  "cam.allDone": ["All done", "全部完成"],
  // Status line
  "status.count": ["{total} triangles", "{total} 个三角面"],
  "status.of": [" of {max} allowed", "，上限 {max}"],
  "status.toomany": [" — too many for So Many Rooms; pick lighter hair, beard or clothes", " — 超过 So Many Rooms 的限额；换更轻的发型、胡须或服装"],
  "unit.y": [" y", " 岁"],
  "unit.cm": [" cm", " 厘米"],
  // Swatches
  "sw.asmade": ["As made", "原版发色"],
  "sw.other": ["Other color", "其他颜色"],
  "sw.natural": ["Natural (skin tone slider)", "自然肤色（用肤色深浅滑杆）"],
  // Download / share / preview
  "dl.building": ["Building…", "正在生成…"],
  "share.copied": ["Link copied: it opens this avatar in the maker.", "链接已复制：打开即回到这个形象。"],
  "share.fail": ["Couldn't copy the link; it's in the address bar now.", "链接复制失败；已在地址栏中。"],
  "preview.status": ["Preview of the download: {hair}eyes follow you, blinking. Change anything to edit again.", "下载效果预览：{hair}眼神跟随、眨眼。改动任何内容即回到编辑。"],
  "preview.hair": ["hair physics, ", "头发物理、"],
  "preview.fail": ["Preview failed: ", "预览失败："],
  "open.notvrm": ["Not a VRM/GLB file", "不是 VRM/GLB 文件"],
  "open.otherTool": ["This avatar was made with another tool. Only avatars made here can be reopened for editing; yours can still be used as it is. (Fix my VRM, linked below, only matters if it's over So Many Rooms' size limits.)", "这个化身由其他工具制作。只有在这里制作的化身才能重新打开编辑；你的化身仍可直接使用。（下面的“修复我的 VRM”只在超过 So Many Rooms 大小时才需要。）"],
  // Handoff (only used when another site opens the maker with ?host=)
  "handoff.send": ["Send to {host}", "发送到 {host}"],
  "handoff.send.title": ["Hands this avatar straight to {host} (the page that opened the maker)", "把这个化身直接交给 {host}（打开本编辑器的那个页面）"],
  "handoff.sentLabel": ["Sent to {host} ✓", "已发送到 {host} ✓"],
  "handoff.sentStatus": ["Sent to {host}.", "已发送到 {host}。"],
  "handoff.closes": [" This window closes now.", " 此窗口即将关闭。"],
  "handoff.waiting": ["Sent, waiting for an answer…", "已发送，等待回应…"],
  "handoff.gone": ["The {host} page that opened this is gone. Download the VRM instead.", "打开本页的 {host} 已关闭。请改为下载 VRM。"],
  "handoff.fail": ["Couldn't send to {host} ({err}). Download the VRM instead.", "发送到 {host} 失败（{err}）。请改为下载 VRM。"],
  "handoff.rejected": ["{host} didn't take the avatar", "{host} 未接收该化身"],
  "handoff.openErr": ["Your avatar from {host} couldn't be opened here: {err} Starting from this one instead.", "来自 {host} 的化身无法在此打开：{err} 改为以此形象开始。"],
  "handoff.reach": ["couldn't reach the page", "无法联系该页面"],
};

// Labels that come from the asset catalogs (tiles, presets, colors,
// expressions): English label -> Chinese. Anything missing here stays English.
const ITEMS = {
  // Eyebrow styles are numbered in the catalog: keep the numbers.
  "1": "1", "2": "2", "3": "3", "4": "4", "5": "5", "6": "6",
  "7": "7", "8": "8", "9": "9", "10": "10", "11": "11", "12": "12",
  // Hair styles
  "Afro": "爆炸头", "Bob": "波波头", "Bob, blunt": "齐切波波头", "Bob, blunt with bangs": "齐切波波头·刘海",
  "Bob, curled under": "内扣波波头", "Bob, curled with bangs": "微卷波波头·刘海", "Bob, inverted": "外翘波波头",
  "Bob, inverted with bangs": "外翘波波头·刘海", "Bob, long": "长波波头", "Braid": "辫子", "Curly": "卷发",
  "Long": "长发", "Long, loose": "披肩长发", "Narrow": "贴头短发", "Ponytail": "马尾", "Shaggy": "蓬松碎发",
  "Short, cropped": "超短发", "Short, layered": "层次短发", "Short, messy": "凌乱短发", "Short, rounded": "圆润短发",
  "Short, side part": "偏分短发", "Short, swept": "侧梳短发", "Straight with bangs": "齐刘海直发",
  "Bald": "光头",
  // Facial hair
  "Stubble": "胡茬", "Full short beard": "短络腮胡", "Goatee": "山羊胡", "Jawline beard": "下颌线胡须", "Long beard": "长须",
  "Moustache": "八字胡", "None": "无",
  // Glasses and masks
  "Black frames": "黑框眼镜", "Half rim": "半框眼镜", "Red frames": "红框眼镜", "Rimless": "无框眼镜",
  "Round, tinted": "圆框墨镜", "Bat mask": "蝙蝠面具", "Devil mask": "恶魔面具", "Domino mask": "眼罩面具",
  "Slit visor": "细缝面罩", "Visor": "护目面罩",
  // Hats and heads
  "Dragon helmet": "龙头盔", "Fedora": "软呢帽", "Fedora, tilted": "斜戴软呢帽", "Faun horns": "羊角",
  "Horned skull helmet": "骷髅角盔", "Horns": "双角", "Motorcycle helmet": "摩托车头盔", "Santa hat": "圣诞帽",
  "Cloche": "钟形帽", "Hero hood": "英雄兜帽", "Hero hood, two-tone": "英雄兜帽·拼色", "Monk hood": "僧侣兜帽",
  "Sorcerer hood": "术士兜帽", "Wizard hood": "法师兜帽", "No hat": "不戴帽",
  // Clothes
  "Ankle boots": "短靴", "Blouse and skirt": "衬衫配半身裙", "Bodice": "束身上衣", "Bodice dress, lace": "蕾丝束身裙",
  "Black bodysuit": "黑色紧身衣", "Boots, red and black": "红黑长靴", "Camisole": "吊带衫", "Cargo trousers": "工装裤",
  "Cloth shoes": "布鞋", "Cuffed boots, green": "绿色筒靴", "Cut-out dress": "镂空连衣裙", "Cyborg suit": "机械战甲",
  "Denim shorts": "牛仔短裤", "Dungarees": "背带裤", "Fitted T-shirt": "修身 T 恤", "Fitted T-shirt and jeans": "修身 T 恤配牛仔裤",
  "Fluted dress": "荷叶边连衣裙", "Full-skirt dress": "大摆连衣裙", "Galactic uniform": "银河制服",
  "Halter dress": "挂脖连衣裙", "Halter dress, midi": "挂脖中长裙", "Halter top": "挂脖上衣", "Harem trousers": "哈伦裤",
  "Hero suit, red": "红色英雄服", "Hero suit, red and black": "红黑英雄服", "Hero suit, split": "拼接英雄服",
  "Hero suit, striped": "条纹英雄服", "Jacket and jeans": "夹克配牛仔裤", "Keyhole dress": "锁孔领连衣裙",
  "Kimono": "和服", "Knee boots, blue": "蓝色及膝靴", "Knee boots, red": "红色及膝靴", "Lace ruffle skirt": "蕾丝荷叶边裙",
  "Long skirt": "长裙", "Long-sleeve shirt and jeans": "长袖衬衫配牛仔裤", "Monk robe": "僧袍", "Neon bodysuit": "霓虹紧身衣",
  "Polo shirt": "Polo 衫", "Shift dress": "直筒连衣裙", "Shirt and jeans": "衬衫配牛仔裤", "Shoes 1": "鞋 1",
  "Shoes 3": "鞋 3", "Shoes 4": "鞋 4", "Shoes 5": "鞋 5", "Shoes 6": "鞋 6", "Sneakers": "运动鞋", "Sorcerer robe": "术士长袍",
  "Space suit": "宇航服", "Sporty top and trousers": "运动套装", "Strapless dress": "抹胸连衣裙",
  "Striped shirt and jeans": "条纹衬衫配牛仔裤", "Suit and tie": "西装领带", "Sweater": "毛衣", "Tank top": "背心",
  "Thigh boots, black": "黑色过膝靴", "Tiered dress": "层叠连衣裙", "Tiered mini skirt": "层叠迷你裙",
  "Tiered skirt": "层叠半身裙", "Top and bottom": "上下装", "Trousers": "长裤", "T-shirt": "T 恤",
  "T-shirt and jeans": "T 恤配牛仔裤", "T-shirt and shorts": "T 恤配短裤", "Tucked T-shirt": "塞腰 T 恤",
  "Viking boots": "维京靴", "Viking trousers": "维京长裤", "Viking tunic": "维京外衣", "White ankle boots": "白色短靴",
  "White T-shirt and jeans": "白 T 恤配牛仔裤", "Wizard robe": "法师长袍", "Barefoot": "赤脚",
  // Ready-made avatars (presets)
  "Alien, visor": "外星人·面罩", "Bald, moustache": "光头·八字胡", "Bodice and harem trousers": "束身衣配哈伦裤",
  "Casual, afro": "休闲·爆炸头", "Casual, long hair": "休闲·长发", "Cloche hat, shift dress": "钟形帽配直筒裙",
  "Cyborg": "机械人", "Devil mask, red suit": "恶魔面具配红服", "Dungarees, teal hair": "背带裤·蓝绿发",
  "Faun, fluted dress": "羊角精灵·荷叶边裙", "Fedora, jawline beard": "软呢帽·下颌胡须", "Full-skirt dress": "大摆连衣裙",
  "Hero, domino mask": "英雄·眼罩", "Hero, hood": "英雄·兜帽", "Heroine, mask": "女英雄·面具",
  "Horned skull helmet": "骷髅角盔", "Kimono": "和服", "Lace dress, long hair": "蕾丝长裙·长发", "Long skirt": "长裙",
  "Monk": "僧侣", "Neon bodysuit": "霓虹紧身衣", "Office, blouse": "职场·女式衬衫", "Office, suit": "职场·西装",
  "Older, cardigan look": "长者·开衫造型", "Older, grey beard": "长者·白须", "Older, midi dress": "长者·中长裙",
  "Santa hat, long beard": "圣诞帽·长须", "Sorceress, purple robe": "女巫·紫袍", "Space officer": "太空军官",
  "Space suit": "宇航服", "Sporty, ponytail": "运动·马尾", "Stubble, long sleeves": "胡茬·长袖", "Summer, braid": "夏日·辫子",
  "Sweater, auburn bob": "毛衣·红褐波波", "Tiered dress, curls": "层叠裙·卷发", "Tiered skirt, camisole": "层叠裙·吊带",
  "Tilted fedora, striped shirt": "斜戴软呢帽·条纹衫", "Viking": "维京", "Warrior, red crest": "战士·红色头冠",
  "White T-shirt, goatee": "白 T 恤·山羊胡", "Wizard, starry robe": "法师·星纹长袍",
  // Colors (eye / hair / skin swatch titles)
  "brown": "棕色", "brownlight": "浅棕", "green": "绿色", "bluegreen": "蓝绿", "blue": "蓝色", "lightblue": "浅蓝",
  "deepblue": "深蓝", "grey": "灰色", "ice": "冰蓝",
  "Black": "黑色", "Dark brown": "深棕", "Brown": "棕色", "Auburn": "红褐", "Red": "红色", "Dark blonde": "深金",
  "Blonde": "金色", "Light blonde": "浅金", "White": "白色", "Grey": "灰色", "Teal": "蓝绿", "Purple": "紫色",
  "Pink": "粉色", "Silver": "银色", "Gold": "金色", "Blue": "蓝色", "Green": "绿色",
  // Expression names (as shown: underscores replaced by spaces)
  "happy": "开心", "relaxed": "放松", "sad": "难过", "angry": "生气", "surprised": "惊讶", "blink": "眨眼",
  "blink left": "左眼眨", "blink right": "右眼眨", "aa": "啊", "ih": "衣", "ou": "哦", "ee": "欸", "oh": "噢",
};

// Face-shape modifiers (pipeline ids; labels alone would collide, e.g. "Size").
const MODS = {
  noseSize: "大小", noseWidth: "宽度", noseLength: "长度", noseDepth: "挺度", noseHump: "鼻梁隆起",
  noseTip: "鼻尖下勾 – 上翘", noseNostrils: "鼻孔", headWidth: "脸宽", headLength: "脸长", chinWidth: "下巴宽",
  chinProminent: "下巴", cheekbones: "颧骨", lips: "嘴唇", mouthWidth: "嘴宽", eyeSize: "眼大小",
  earSize: "大小", earWing: "招风", earPointed: "尖耳",
};
const MOD_GROUPS = { Nose: "鼻子", Face: "脸型", Ears: "耳朵" };

export const lang = () => current;

export function t(key, args) {
  const pair = UI[key];
  let s = pair ? (current === "zh" ? pair[1] : pair[0]) : key;
  if (args) for (const [k, v] of Object.entries(args)) s = s.split(`{${k}}`).join(v);
  return s;
}

/** Translate an English catalog label (tile, preset, color, expression). */
export function L(en) {
  return current === "zh" ? ITEMS[en] ?? en : en;
}

export function modifier(m) {
  return current === "zh" ? MODS[m.id] ?? m.label : m.label;
}

export function modifierGroup(g) {
  return current === "zh" ? MOD_GROUPS[g] ?? g : g;
}

/** Re-translate everything marked with data-i18n / -title / -placeholder. */
export function applyStatic() {
  for (const el of document.querySelectorAll("[data-i18n]")) el.textContent = t(el.dataset.i18n);
  for (const el of document.querySelectorAll("[data-i18n-title]")) el.title = t(el.dataset.i18nTitle);
  for (const el of document.querySelectorAll("[data-i18n-placeholder]")) el.placeholder = t(el.dataset.i18nPlaceholder);
  const neutral = document.querySelector("#expr option[value='']");
  if (neutral) neutral.textContent = t("expr.neutral");
  document.documentElement.lang = current === "zh" ? "zh-CN" : "en";
  document.title = t("ui.title");
  for (const b of document.querySelectorAll("#lang button")) b.classList.toggle("on", b.dataset.lang === current);
}

const listeners = [];
export function onChange(fn) {
  listeners.push(fn);
}

// Tell the desktop shell which language the page is showing, so its title bar
// can follow. `window.ipc` only exists inside the shell (wry installs it); in a
// plain browser this is a no-op.
function tellShell() {
  try { window.ipc?.postMessage("lang:" + current); } catch {}
}

export function setLang(v) {
  if ((v !== "en" && v !== "zh") || v === current) return;
  current = v;
  try { localStorage.setItem(STORE, v); } catch {}
  applyStatic();
  for (const fn of listeners) fn();
  tellShell();
}

// Wire the switch (its markup is static in index.html) and apply the language
// now: module scripts run after the HTML is parsed, so the panel is translated
// before any asset has loaded.
for (const b of document.querySelectorAll("#lang button")) {
  b.addEventListener("click", () => setLang(b.dataset.lang));
}
applyStatic();
tellShell();
