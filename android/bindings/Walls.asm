classWriter.visit(V11, ACC_PUBLIC | ACC_FINAL | ACC_SUPER, "app/kabewe/engine/Walls", null, "android/service/wallpaper/WallpaperService", null);
classWriter.visitNestMember("app/kabewe/engine/Walls$Player");
classWriter.visitNestMember("app/kabewe/engine/Walls$Player$PowerModeReceiver");
classWriter.visitNestMember("app/kabewe/engine/Walls$Player$WallpaperGestures");
classWriter.visitInnerClass("android/graphics/Shader$TileMode", "android/graphics/Shader", "TileMode", ACC_PUBLIC | ACC_FINAL | ACC_STATIC | ACC_ENUM);
classWriter.visitInnerClass("app/kabewe/engine/Walls$Player", "app/kabewe/engine/Walls", "Player", ACC_FINAL);
classWriter.visitInnerClass("android/service/wallpaper/WallpaperService$Engine", "android/service/wallpaper/WallpaperService", "Engine", ACC_PUBLIC);
classWriter.visitInnerClass("app/kabewe/engine/Walls$Player$PowerModeReceiver", "app/kabewe/engine/Walls$Player", "PowerModeReceiver", 0);
classWriter.visitInnerClass("app/kabewe/engine/Walls$Player$WallpaperGestures", "app/kabewe/engine/Walls$Player", "WallpaperGestures", 0);
classWriter.visitInnerClass("java/lang/invoke/MethodHandles$Lookup", "java/lang/invoke/MethodHandles", "Lookup", ACC_PUBLIC | ACC_FINAL | ACC_STATIC);
{
fieldVisitor = classWriter.visitField(ACC_STATIC, "colors", "[[I", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PRIVATE | ACC_STATIC, "heights", "Ljava/lang/ThreadLocal;", "Ljava/lang/ThreadLocal<[I>;", null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC, "<init>", "()V", null, null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "android/service/wallpaper/WallpaperService", "<init>", "()V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_STATIC | ACC_NATIVE, "deadline", "(JIZIZJ)J", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "draw", "(Landroid/graphics/Canvas;ILandroid/graphics/Bitmap;J)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_NATIVE, "onCreateEngine", "()Landroid/service/wallpaper/WallpaperService$Engine;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_STATIC | ACC_NATIVE, "lambda$static$0", "()[I", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC, "<clinit>", "()V", null, null);
methodVisitor.visitLdcInsn("kabewe");
methodVisitor.visitMethodInsn(INVOKESTATIC, "java/lang/System", "loadLibrary", "(Ljava/lang/String;)V", false);
methodVisitor.visitMethodInsn(INVOKESTATIC, "app/kabewe/engine/Walls", "rustStatic", "()V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_STATIC, "bind0", "()Ljava/util/function/Supplier;", null, null);
methodVisitor.visitInvokeDynamicInsn("get", "()Ljava/util/function/Supplier;", new Handle(Opcodes.H_INVOKESTATIC, "java/lang/invoke/LambdaMetafactory", "metafactory", "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/invoke/MethodType;Ljava/lang/invoke/MethodType;Ljava/lang/invoke/MethodHandle;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/CallSite;", false), new Object[]{Type.getType("()Ljava/lang/Object;"), new Handle(Opcodes.H_INVOKESTATIC, "app/kabewe/engine/Walls", "lambda$static$0", "()[I", false), Type.getType("()[I")});
methodVisitor.visitInsn(ARETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_STATIC | ACC_NATIVE, "rustStatic", "()V", null, null);
methodVisitor.visitEnd();
}
