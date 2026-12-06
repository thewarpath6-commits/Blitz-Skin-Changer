const DB_NAME = "blitz-skin-changer";
const STORE = "skins";
const $ = (id) => document.getElementById(id);
let db;

function openDb() {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open(DB_NAME, 1);
    request.onupgradeneeded = () => request.result.createObjectStore(STORE, { keyPath: "id" });
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}
function allSkins() {
  return new Promise((resolve, reject) => {
    const request = db.transaction(STORE).objectStore(STORE).getAll();
    request.onsuccess = () => resolve(request.result.sort((a,b) => b.createdAt-a.createdAt));
    request.onerror = () => reject(request.error);
  });
}
function saveSkin(skin) {
  return new Promise((resolve,reject) => {
    const tx = db.transaction(STORE,"readwrite");
    tx.objectStore(STORE).put(skin);
    tx.oncomplete = resolve;
    tx.onerror = () => reject(tx.error);
  });
}
function deleteSkin(id) {
  return new Promise((resolve,reject) => {
    const tx = db.transaction(STORE,"readwrite");
    tx.objectStore(STORE).delete(id);
    tx.oncomplete = resolve;
    tx.onerror = () => reject(tx.error);
  });
}
function safeText(value) {
  return String(value).replace(/[&<>"']/g, c => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));
}
function fileToAsset(file,index) {
  return new Promise((resolve,reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      const image = new Image();
      image.onload = () => resolve({
        id: crypto.randomUUID(),
        name: file.name,
        type: file.type,
        size: file.size,
        width: image.naturalWidth,
        height: image.naturalHeight,
        dataUrl: reader.result,
        order: index
      });
      image.onerror = () => reject(new Error(file.name + " is not a readable image"));
      image.src = reader.result;
    };
    reader.onerror = () => reject(reader.error);
    reader.readAsDataURL(file);
  });
}
async function render() {
  const skins = await allSkins();
  $("skin-count").textContent = skins.length;
  $("empty-state").hidden = skins.length > 0;
  $("skin-list").innerHTML = skins.map(skin => `
    <article class="skin-card">
      <div class="skin-card-head"><div><h3>${safeText(skin.name)}</h3><p>${safeText(skin.notes || "No notes")} · ${skin.assets.length} texture(s)</p></div><span class="tank-tag">${safeText(skin.tankId)}</span></div>
      <div class="thumbs">${skin.assets.map(asset => `<img class="thumb" src="${asset.dataUrl}" alt="${safeText(asset.name)}" data-skin="${skin.id}" data-asset="${asset.id}">`).join("")}</div>
      <div class="card-actions"><button data-export="${skin.id}">Export manifest</button><button data-edit="${skin.id}">Edit notes</button><button class="danger" data-delete="${skin.id}">Delete</button></div>
    </article>`).join("");
  $("storage-status").textContent = "Saved on this device · IndexedDB";
}
$("texture-files").addEventListener("change", () => {
  const files = [...$("texture-files").files];
  $("selected-files").textContent = files.length ? files.map(f => f.name).join(" · ") : "No images selected";
});
$("skin-form").addEventListener("submit", async event => {
  event.preventDefault();
  const files = [...$("texture-files").files];
  if (!files.length) { alert("Add at least one texture image first."); return; }
  if (files.some(file => !["image/png","image/jpeg","image/webp"].includes(file.type))) { alert("Only PNG, JPG and WebP images are supported in this first version."); return; }
  try {
    const assets = await Promise.all(files.map(fileToAsset));
    const skin = {
      id: crypto.randomUUID(), schemaVersion: 1,
      name: $("skin-name").value.trim(), tankId: $("tank-id").value.trim(),
      notes: $("skin-notes").value.trim(), createdAt: Date.now(), assets
    };
    if (!skin.name || !skin.tankId) throw new Error("Enter a skin name and tank identifier.");
    await saveSkin(skin);
    event.target.reset();
    $("selected-files").textContent = "No images selected";
    await render();
  } catch (error) { alert("Could not save skin: " + error.message); }
});
function downloadJson(data, filename) {
  const blob = new Blob([JSON.stringify(data,null,2)], {type:"application/json"});
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url; a.download = filename; a.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
$("skin-list").addEventListener("click", async event => {
  const image = event.target.closest("img[data-asset]");
  if (image) {
    const skin = (await allSkins()).find(s => s.id === image.dataset.skin);
    const asset = skin.assets.find(a => a.id === image.dataset.asset);
    $("preview-content").innerHTML = `<img src="${asset.dataUrl}" alt="${safeText(asset.name)}"><p>${safeText(asset.name)} · ${asset.width} × ${asset.height} px</p>`;
    $("preview-dialog").showModal();
    return;
  }
  const exportId = event.target.dataset.export;
  const deleteId = event.target.dataset.delete;
  const editId = event.target.dataset.edit;
  if (exportId) {
    const skin = (await allSkins()).find(s => s.id === exportId);
    downloadJson({schema_version:1,skin_id:skin.id,tank_id:skin.tankId,display_name:skin.name,description:skin.notes,assets:skin.assets.map(a=>({asset_id:a.id,file:a.name,format:a.type,width:a.width,height:a.height,data_url:a.dataUrl}))}, skin.id + "-manifest.json");
  } else if (deleteId && confirm("Delete this skin and its locally stored images?")) {
    await deleteSkin(deleteId); await render();
  } else if (editId) {
    const skin = (await allSkins()).find(s => s.id === editId);
    const notes = prompt("Update notes", skin.notes || "");
    if (notes !== null) { skin.notes = notes; await saveSkin(skin); await render(); }
  }
});
$("export-all").addEventListener("click", async () => {
  const skins = await allSkins();
  downloadJson({app:"Blitz Skin Changer",schema_version:1,exported_at:new Date().toISOString(),skins}, "blitz-skin-library.json");
});
$("close-preview").addEventListener("click", () => $("preview-dialog").close());
(async () => {
  try {
    db = await openDb();
    await render();
    if ("serviceWorker" in navigator && location.protocol.startsWith("http")) navigator.serviceWorker.register("service-worker.js").catch(()=>{});
  } catch (error) {
    $("storage-status").textContent = "Local storage unavailable";
    console.error(error);
  }
})();