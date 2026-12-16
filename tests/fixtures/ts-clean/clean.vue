<template>
  <!-- HTML comments are not our concern -->
  <div>{{ message }}</div>
</template>

<script setup lang="ts">
const message = "hello";
</script>

<style scoped>
/* CSS comments are not our concern either */
div { color: red; }
</style>
