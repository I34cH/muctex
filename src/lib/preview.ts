import * as pdfjs from 'pdfjs-dist'

pdfjs.GlobalWorkerOptions.workerSrc = new URL('pdfjs-dist/build/pdf.worker.min.mjs', import.meta.url).toString()

/** Đổi nội dung file thành ảnh xem được. PDF thì vẽ trang đầu. */
export async function preview(path: string, data: ArrayBuffer) {
  if (!/\.pdf$/i.test(path)) {
    // SVG phải có kiểu; ảnh khác trình duyệt tự nhận. Trong <img>, mã trong SVG không chạy.
    const type = /\.svg$/i.test(path) ? 'image/svg+xml' : ''
    return { path, url: URL.createObjectURL(new Blob([data], { type })), info: '' }
  }
  const loading = pdfjs.getDocument({ data: new Uint8Array(data) })
  try {
    const pdf = await loading.promise
    const page = await pdf.getPage(1)
    const { width, height } = page.getViewport({ scale: 1 })
    const viewport = page.getViewport({ scale: 1600 / Math.max(width, height) })
    const canvas = document.createElement('canvas')
    canvas.width = Math.ceil(viewport.width)
    canvas.height = Math.ceil(viewport.height)
    await page.render({ canvas, viewport }).promise
    const blob = await new Promise<Blob | null>((done) => canvas.toBlob(done))
    return { path, url: URL.createObjectURL(blob!), info: `PDF, trang 1 / ${pdf.numPages}` }
  } catch (e) {
    throw `Không xem được ${path}: ${e}`
  } finally {
    void loading.destroy()
  }
}
