# GlassMeter

可复用的玻璃质感额度/进度条。组件不依赖业务代码，复制整个 `glass-meter` 目录即可在其他 Svelte 项目中使用。

## 使用

```svelte
<script lang="ts">
  import GlassMeter from "./glass-meter/GlassMeter.svelte";
</script>

<GlassMeter
  percent={63}
  label="周额度剩余"
  width="100%"
  height={22}
  radius={8}
  color="#5cc98a"
  trackColor="#1a1c21"
  particleCount={90}
/>
```

## 参数

| 参数 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `percent` | `number \| null` | 必填 | 进度百分比，范围 0–100；`null` 表示无数据。 |
| `label` | `string` | `"进度"` | 无障碍标签。 |
| `width` | `number \| string` | `"100%"` | 组件宽度；数字按 px 处理，也可传 `"240px"`、`"12rem"` 等 CSS 值。 |
| `height` | `number` | `22` | 轨道高度，单位 px。 |
| `radius` | `number` | `8` | 外圆角，单位 px；会自动限制在高度的一半以内。 |
| `color` | `string` | `var(--m3c-primary, #5cc98a)` | 填充、粒子、末端亮边的主色；可传任意 CSS 颜色。 |
| `trackColor` | `string` | `#1a1c21` | 空轨道的底色，会在此基础上生成渐变。 |
| `particleCount` | `number` | `90` | 粒子数量；设为 `0` 可关闭粒子。 |
| `animated` | `boolean` | `true` | 是否启用宽度过渡和粒子闪烁。 |
| `transitionMs` | `number` | `500` | 进度变化过渡时长，单位毫秒。 |

需要减少动态效果时，显式传入 `animated={false}` 即可停止宽度过渡和粒子闪烁。

## 说明

- 进度值会限制在 0–100，超出范围不会撑破轨道。
- 圆角、颜色、宽高和粒子密度都可以从外部调整，不需要改组件样式。
- 轨道内部的网格颗粒是固定装饰层，粒子层的颜色跟随 `color`。
- 数值参数传入 NaN 或无限值时会回退到默认值，避免生成无效 CSS。
