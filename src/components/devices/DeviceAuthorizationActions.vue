<script setup lang="ts">
import { ref, watch } from "vue";
import { Check, ShieldCheck, ShieldOff, X } from "lucide-vue-next";
import { useLocale } from "@/i18n";

interface Props {
  approved: boolean;
  trusted: boolean;
  pending?: boolean;
  canReview: boolean;
  initialHours: number;
}

const props = withDefaults(defineProps<Props>(), {
  pending: false,
});

const emit = defineEmits<{
  allow: [trusted:boolean,hours:number];
  reject: [];
  forget: [];
}>();
const { t } = useLocale();
const permanent = ref(false);
const defaults = () => [0,1,24,168].includes(props.initialHours) ? props.initialHours : 0;
const hours = ref(defaults());
watch(() => props.canReview, () => {
  permanent.value = false;
  hours.value = defaults();
});
</script>

<template>
  <div class="device-actions">
    <template v-if="approved">
      <button class="revoke-button" type="button" :disabled="pending" @click="emit('reject')">
        <ShieldOff :size="14" /> {{ trusted ? t("devices.revokeTrust") : t("devices.endSession") }}
      </button>
      <button class="reject-button" type="button" :disabled="pending" @click="emit('forget')">
        <X :size="14" /> {{ t("devices.forget") }}
      </button>
    </template>
    <template v-else-if="canReview">
      <div class="review">
        <div v-if="!permanent" class="expiry" role="group" :aria-label="t('device.expiryTitle')">
          <span>{{ t("device.expiryTitle") }}</span>
          <button v-for="value in [0,1,24,168]" :key="value" type="button" :disabled="pending"
            :aria-pressed="hours===value" @click="hours=value">
            {{ value===0?t("device.untilServiceStops"):value===168?t("device.expiryDay",{count:7}):t("device.expiryHour",{count:value}) }}
          </button>
        </div>
        <label>
          <input type="checkbox" v-model="permanent" :disabled="pending"/>
          <span>{{ t("device.trustTitle") }}<small>{{t("device.trustHint")}}</small></span>
        </label>
      </div>
      <button class="approve-button" type="button" :disabled="pending" @click="emit('allow', permanent, hours)">
        <component :is="permanent?ShieldCheck:Check" :size="15" /> {{ t(pending?"devices.processing":permanent?"devices.trustAndAllow":"device.allow") }}
      </button>
      <button class="reject-button" type="button" :disabled="pending" @click="emit('reject')">
        <X :size="14" /> {{ t("devices.reject") }}
      </button>
    </template>
    <button v-else class="reject-button" type="button" :disabled="pending" @click="emit('forget')">
      <X :size="14" /> {{ t("devices.forget") }}
    </button>
  </div>
</template>

<style scoped>
.review {flex-basis:100%;font-size:var(--text-sm);display:grid;gap:12px;padding:14px;border-radius:var(--radius-md);background:var(--color-surface-page);margin-bottom:5px;}
.expiry,.review label {display:flex;gap:6px;align-items:center;flex-wrap:wrap;}
.review label {align-items:flex-start;cursor:pointer;gap:8px;}
.review input {accent-color:var(--color-brand-primary);width:15px;height:15px;margin-top:2px;}
.review label span {flex:1;min-width:0;}
.review small {display:block;color:var(--color-text-secondary);font-size:var(--text-xs);line-height:1.6;margin-top:2px;}
.expiry span {margin-right:4px;}
.expiry button {padding:6px 9px;background:var(--color-surface-card);border:1px solid var(--color-border);border-radius:6px;font-size:var(--text-xs);font-weight:500;color:var(--color-text-secondary);}
.expiry button[aria-pressed=true] {background:var(--color-brand-primary-soft);border-color:var(--color-ring);color:var(--color-text-brand);}
button:not(:disabled) {cursor:pointer;}
.device-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  margin-top: 16px;
}

.approve-button,
.reject-button,
.revoke-button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 4px;
  min-height: 32px;
  padding: 0 12px;
  border-radius: var(--radius-md);
  font-size: var(--text-sm);
  font-weight: var(--weight-medium);
}

.approve-button {
  color: var(--color-text-inverse);
  background: var(--color-brand-primary);
  border: 1px solid var(--color-brand-primary);
}



.reject-button,
.revoke-button {
  color: var(--color-text-secondary);
  background: var(--color-surface-card);
  border: 1px solid var(--color-border);
}

.approve-button:disabled,
.trust-button:disabled,
.reject-button:disabled,
.revoke-button:disabled {
  cursor: wait;
  opacity: 0.6;
}
</style>
