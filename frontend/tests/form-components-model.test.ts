// @vitest-environment happy-dom
import {mount} from "@vue/test-utils";
import {describe, expect, it} from "vitest";

import LrInput from "../src/rebuild/components/LrInput.vue";
import LrSearchField from "../src/rebuild/components/LrSearchField.vue";
import LrSelect from "../src/rebuild/components/LrSelect.vue";
import LrTabs from "../src/rebuild/components/LrTabs.vue";

describe("表单基础组件 v-model 兼容", () => {
  it("LrInput 同时发出 update 与 update:modelValue", async () => {
    const wrapper = mount(LrInput, {
      props: {id: "field", modelValue: "", label: "名称"},
    });

    await wrapper.find("input").setValue("验证值");

    expect(wrapper.emitted("update")?.[0]).toEqual(["验证值"]);
    expect(wrapper.emitted("update:modelValue")?.[0]).toEqual(["验证值"]);
  });

  it("LrSelect 同时发出 update 与 update:modelValue", async () => {
    const wrapper = mount(LrSelect, {
      props: {
        id: "select",
        modelValue: "a",
        options: [
          {value: "a", label: "A"},
          {value: "b", label: "B"},
        ],
      },
    });

    await wrapper.find("select").setValue("b");

    expect(wrapper.emitted("update")?.[0]).toEqual(["b"]);
    expect(wrapper.emitted("update:modelValue")?.[0]).toEqual(["b"]);
  });

  it("LrSearchField 同时发出 update 与 update:modelValue", async () => {
    const wrapper = mount(LrSearchField, {
      props: {modelValue: ""},
    });

    await wrapper.find("input").setValue("Rust");

    expect(wrapper.emitted("update")?.[0]).toEqual(["Rust"]);
    expect(wrapper.emitted("update:modelValue")?.[0]).toEqual(["Rust"]);
  });

  it("LrTabs 同时发出 update 与 update:modelValue", async () => {
    const wrapper = mount(LrTabs, {
      props: {
        modelValue: "a",
        tabs: [
          {value: "a", label: "A"},
          {value: "b", label: "B"},
        ],
      },
    });

    await wrapper.findAll("button")[1].trigger("click");

    expect(wrapper.emitted("update")?.[0]).toEqual(["b"]);
    expect(wrapper.emitted("update:modelValue")?.[0]).toEqual(["b"]);
  });
});
