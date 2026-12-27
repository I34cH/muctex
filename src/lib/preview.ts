import * as pdfjs from 'pdfjs-dist'

pdfjs.GlobalWorkerOptions.workerSrc = new URL('pdfjs-dist/build/pdf.worker.min.mjs', import.meta.url).toString()

/** `pages` bằng 0 nghĩa là ảnh thường, không phải PDF. */
export type Preview = { url: string; page: number; pages: number }

/** Đổi nội dung file thành ảnh xem được. PDF thì vẽ một trang. */
export async function preview(path: string, data: ArrayBuffer, page = 1): Promise<Preview> {
  if (!/\.pdf$/i.test(path)) {
    // SVG phải có kiểu; ảnh khác trình duyệt tự nhận. Trong <img>, mã trong SVG không chạy.
    const type = /\.svg$/i.test(path) ? 'image/svg+xml' : ''
    return { url: URL.createObjectURL(new Blob([data], { type })), page: 1, pages: 0 }
  }
  // pdf.js lấy luôn bộ đệm được đưa vào, nên phải đưa bản sao
  const loading = pdfjs.getDocument({ data: new Uint8Array(data.slice(0)) })
  try {
    const pdf = await loading.promise
    page = Math.min(Math.max(page, 1), pdf.numPages)
    const sheet = await pdf.getPage(page)
    const { width, height } = sheet.getViewport({ scale: 1 })
    const viewport = sheet.getViewport({ scale: 1600 / Math.max(width, height) })
    const canvas = document.createElement('canvas')
    canvas.width = Math.ceil(viewport.width)
    canvas.height = Math.ceil(viewport.height)
    await sheet.render({ canvas, viewport }).promise
    const blob = await new Promise<Blob | null>((done) => canvas.toBlob(done))
    return { url: URL.createObjectURL(blob!), page, pages: pdf.numPages }
  } catch (e) {
    throw `Không xem được ${path}: ${e}`
  } finally {
    void loading.destroy()
  }
}
