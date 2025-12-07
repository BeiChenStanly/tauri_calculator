<script setup lang="ts">
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
const expression = ref("");
const result = ref("");
async function calculate() {
  try {
    result.value = await invoke("calculate_expression", {
      expression: expression.value,
    });
  } catch (e) {
    result.value = "Error: " + e;
  }
}
</script>

<template>
  <el-container direction="vertical">
    <el-row justify="center">
      <h1>Calculator</h1>
    </el-row>
    <el-main>
      <el-row justify="center">
        <el-col :span="16">
          <el-input v-model="expression" placeholder="Enter..."></el-input>
        </el-col>
        <el-button @click="calculate">Calculate</el-button>
      </el-row>
      <el-row justify="center">
        <el-text size="large">Result: {{ result }}</el-text>
      </el-row>
    </el-main>
  </el-container>
</template>

<style scoped></style>
<style></style>