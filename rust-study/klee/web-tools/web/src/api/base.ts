import axios from "axios";
import { ElMessage } from "element-plus";
import type { BaseResponse } from "./types";

const httpService = axios.create({
  baseURL: import.meta.env.VITE_API_BASE_URL ?? "/api",
  timeout: 10_000,
});

// 请求拦截器：附加 token 等
httpService.interceptors.request.use((config) => {
  const token = localStorage.getItem("token");
  if (token) config.headers.Authorization = `Bearer ${token}`;
  return config;
});

// 响应拦截器：统一解包 BaseResponse、统一错误提示
httpService.interceptors.response.use(
  (response) => {
    const res = response.data as BaseResponse;
    if (res.code !== 0) {
      ElMessage.error(res.message || "请求失败");
      return Promise.reject(new Error(res.message));
    }
    return response;
  },
  (error) => {
    ElMessage.error(error.message || "网络错误");
    return Promise.reject(error);
  },
);

// 空白实例：给第三方 / 非 BaseResponse 接口用，无拦截器
const rawRequest = axios.create({
  timeout: 10_000,
});

export { httpService, rawRequest, type BaseResponse };
