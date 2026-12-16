<template>
  <!-- this HTML comment is never flagged -->
  <div>ok</div>
</template>

<script setup lang="ts">
// line comment inside the setup block
const a = 1;
</script>

<script lang="js">
/* block comment in a plain js block */
const b = 2;
</script>
