export class UserService {
  getUser(id: number) {
    return this.http.get(id);
  }

  getUserLegacy(id: number) { return null; }
}
