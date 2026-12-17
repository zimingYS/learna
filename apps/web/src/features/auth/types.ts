export interface User {
  id: string;
  email: string;
  displayName: string;
  timezone: string;
  createdAt: string;
  updatedAt: string;
}

export interface SessionResponse {
  user: User;
  csrfToken: string;
  currentLearningDate: string;
}

export interface LoginInput {
  email: string;
  password: string;
}

export interface RegisterInput {
  email: string;
  password: string;
  displayName?: string;
  timezone: string;
}
