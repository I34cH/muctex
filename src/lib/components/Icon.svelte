<script module lang="ts">
  const paths = {
    drop: 'M12 3c3.500 4.500 6 7.800 6 11a6 6 0 0 1-12 0c0-3.200 2.500-6.500 6-11z',
    sidebar: 'M4 5h16v14H4zM9 5v14',
    file: 'M6 3h8l4 4v14H6zM14 3v4h4',
    newFile: 'M6 3h8l4 4v14H6zM12 11v6M9 14h6',
    folder: 'M3 6h6l2 2h10v11H3z',
    newFolder: 'M3 6h6l2 2h10v11H3zM12 11v5M9.500 13.500h5',
    chevron: 'M9 6l6 6-6 6',
    save: 'M5 4h11l3 3v13H5zM8 4v5h7M8 20v-6h8v6',
    export: 'M12 15V4M8 8l4-4 4 4M5 13v7h14v-7',
    play: 'M8 5l11 7-11 7z',
    stop: 'M6 6h12v12H6z',
    outline: 'M4 6h16M8 12h12M8 18h12M4 12h.01M4 18h.01',
    search: 'M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM16 16l5 5',
    omega: 'M4 19h5v-2c-2-1-3-3.500-3-6a6 6 0 0 1 12 0c0 2.500-1 5-3 6v2h5',
    pencil: 'M4 20l1-4L16 5l3 3L8 19zM14 7l3 3',
    trash: 'M5 7h14M10 4h4M7 7l1 13h8l1-13',
    star: 'M12 4l2.400 5 5.600.700-4 3.800 1 5.500-5-2.700-5 2.700 1-5.500-4-3.800 5.600-.700z',
    close: 'M6 6l12 12M18 6L6 18',
    bold: 'M7 5h6a3.500 3.500 0 0 1 0 7H7zM7 12h7a3.500 3.500 0 0 1 0 7H7z',
    italic: 'M10 5h8M6 19h8M14 5l-4 14',
    heading: 'M6 5v14M18 5v14M6 12h12',
    math: 'M18 6V4H6l7 8-7 8h12v-2',
    display: 'M7 4H4v16h3M17 4h3v16h-3M12 8v8M8 12h8',
    fraction: 'M5 12h14M12 6h.01M12 18h.01',
    itemize: 'M9 6h11M9 12h11M9 18h11M4 6h.01M4 12h.01M4 18h.01',
    enumerate: 'M10 6h10M10 12h10M10 18h10M4 4h1v4M4 11h2l-2 3h2M4 16h2v4H4M4 18h2',
    table: 'M4 5h16v14H4zM4 10h16M4 15h16M10 5v14',
    figure: 'M4 5h16v14H4zM4 16l5-5 4 4 3-3 4 4M15 9h.01',
    target: 'M12 6a6 6 0 1 0 0 12 6 6 0 0 0 0-12zM12 2v6M12 16v6M2 12h6M16 12h6',
    plus: 'M12 5v14M5 12h14',
    minus: 'M5 12h14',
    fit: 'M3 12h18M7 8l-4 4 4 4M17 8l4 4-4 4',
    more: 'M12 5h.01M12 12h.01M12 19h.01',
    image: 'M4 5h16v14H4zM4 16l5-5 4 4 3-3 4 4M15 9h.01',
    home: 'M4 11l8-7 8 7v9h-5v-6H9v6H4z',
    copy: 'M9 9h11v11H9zM5 15H4V4h11v1',
    link: 'M10 14a4 4 0 0 0 6 0l3-3a4 4 0 0 0-6-6l-1 1M14 10a4 4 0 0 0-6 0l-3 3a4 4 0 0 0 6 6l1-1',
    download: 'M12 4v11M8 11l4 4 4-4M5 17v3h14v-3',
    upload: 'M12 16V5M8 9l4-4 4 4M5 17v3h14v-3',
    archive: 'M4 5h16v4H4zM6 9v10h12V9M10 13h4',
    external: 'M14 4h6v6M20 4l-9 9M18 14v6H4V6h6',
    left: 'M15 6l-6 6 6 6',
    right: 'M9 6l6 6-6 6',
    check: 'M5 13l4 4L19 7',
  }
  export type IconName = keyof typeof paths
</script>

<script lang="ts">
  let { name }: { name: IconName } = $props()
</script>

<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width={name === 'more' ? 3 : 1.7}
  stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d={paths[name]} /></svg>
