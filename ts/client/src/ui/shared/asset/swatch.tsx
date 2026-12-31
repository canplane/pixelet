// @pxl/client/ui/shared/asset/swatch.tsx

import { type StyleProp, View, type ViewStyle } from "react-native";

import type { u16 } from "@xpute/kit/abi/word.ts";
import {
  DECOR_BOAT,
  DECOR_CAR,
  DECOR_TRAIN,
  DECOR_TREE,
} from "@/ui/shared/asset/decor.spec.ts";
import { type Cube, cubeHex } from "@/ui/shared/asset/catalog.ts";
import type { GlyphName } from "@/ui/shared/component/icon.tsx";

interface CubeSwatchProps {
  cube: Cube;
  size: number;
  radius: number;
  style?: StyleProp<ViewStyle>;
}

export function CubeSwatch({ cube, size, radius, style }: CubeSwatchProps) {
  return (
    <View
      style={[
        {
          width: size,
          height: size,
          borderRadius: radius,
          backgroundColor: cubeHex(cube) ?? undefined,
        },
        style,
      ]}
    />
  );
}

const DECOR_GLYPH: Readonly<Record<number, GlyphName>> = {
  [DECOR_TREE]: "tree",
  [DECOR_BOAT]: "sailboat",
  [DECOR_CAR]: "car",
  [DECOR_TRAIN]: "train.side.front.car",
};

export function decorGlyph(id: u16): GlyphName {
  return DECOR_GLYPH[id];
}

export function selectionRing(
  ground: string,
  ink: string,
  width: number,
): string {
  return `0 0 0 1px ${ground}, 0 0 0 ${1 + width}px ${ink}`;
}
