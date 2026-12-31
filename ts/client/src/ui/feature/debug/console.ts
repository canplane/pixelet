// @pxl/client/ui/feature/debug/console.ts

/**
 * What every build puts on the console. `pxl.perf` holds what the profiler panel exports,
 * computed on the client from what the core's profiler holds. `report()` gives
 * the summary of the profiler's window as text, and `read()` gives the same
 * summary as values. `trace()` saves the window as a trace for
 * ui.perfetto.dev. `drive()` takes the one standard measurement, driven the same way each time (perf/drive.ts).
 * `pxl.view.at(x, y)` hovers the pointer at a point of the view, in its
 * logical pixels, and gives as text what the drawn pixel there draws: the
 * words the GPU's ray left at it, read back (perf/view.ts `perfViewReadAt`), the
 * line `report()` shows for the pointer. `pxl.view.go({...})` puts the camera at a place and
 * sets settings by name, so one view is had again (script/perf/shot.py).
 */

import * as camera from "@/service/core/camera.ts";
import * as input from "@/service/core/input.ts";
import * as setting from "@/service/core/setting.ts";
import { SETTING } from "@/ui/shared/setting.ts";
import { perfDrive } from "./perf/drive.ts";
import { perfReportText, pointerText } from "./perf/report.ts";
import { perfTraceSave } from "./perf/trace.ts";
import { perfReportRead, perfViewReadAt } from "./perf/view.ts";

/** A step to a view: settings, each by its name with its number or its option's name; and
 * either a place to go to, in degrees, or what a hand adds to the camera where it stands, the
 * wheel's `deltaY` and the tilt and the turn in degrees. The camera takes no hand while it is on
 * its way, so a step has not both. */
interface Go {
  lon?: number;
  lat?: number;
  wheel?: number;
  tilt?: number;
  turn?: number;
  settings?: Record<string, number | string>;
}

const RAD = Math.PI / 180;

function go({
  lon,
  lat,
  wheel = 0,
  tilt = 0,
  turn = 0,
  settings = {},
}: Go): void {
  if (lon !== undefined && (wheel || tilt || turn))
    throw new Error("a place and a hand's move are two steps");
  for (const [name, value] of Object.entries(settings)) {
    const s = (
      SETTING as Record<
        string,
        { key: number; options?: Record<string, number> }
      >
    )[name];
    const n = typeof value === "string" ? s?.options?.[value] : value;
    if (!s || n === undefined) throw new Error(`no setting ${name} ${value}`);
    setting.set(s.key, n);
  }
  if (lon !== undefined && lat !== undefined) camera.goto(lon, lat);
  if (wheel) input.wheel(wheel);
  if (tilt || turn) {
    input.setDragMode("rotate");
    input.tilt(tilt * RAD);
    input.rotate(turn * RAD);
    input.setDragMode("none");
  }
}

/** Call this once the core has booted: the profiler `pxl.perf` reads is the
 * core's. */
export function installConsole(): void {
  const g = globalThis as { pxl?: unknown };
  g.pxl = {
    perf: {
      report: async () => perfReportText(await perfReportRead()),
      read: perfReportRead,
      trace: perfTraceSave,
      drive: async () => perfReportText(await perfDrive()),
    },
    view: {
      go,
      at: async (x: number, y: number) => {
        const view = await perfViewReadAt(x, y);
        return view === null
          ? "  pointer no words landed: no world is drawn at that pixel"
          : pointerText(view);
      },
    },
  };
}
