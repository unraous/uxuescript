import { expect, it } from "vitest";
import { optionalPositiveNumber } from "@/composables/useConfig/schemas";

it("disables a course setting only when blank and accepts fractional values", () => {
  expect(optionalPositiveNumber.parse("")).toBeNull();
  expect(optionalPositiveNumber.parse("0.5")).toBe(0.5);
  for (const input of ["0", "Infinity"]) {
    expect(optionalPositiveNumber.safeParse(input).success).toBe(false);
  }
});
