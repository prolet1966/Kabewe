classWriter.visit(V11, ACC_SUPER, "app/kabewe/engine/Core$BitmapCache", "Landroid/util/LruCache<Ljava/lang/String;Landroid/graphics/Bitmap;>;", "android/util/LruCache", null);
classWriter.visitNestHost("app/kabewe/engine/Core");
classWriter.visitInnerClass("app/kabewe/engine/Core$BitmapCache", "app/kabewe/engine/Core", "BitmapCache", ACC_STATIC);
{
methodVisitor = classWriter.visitMethod(0, "<init>", "(I)V", null, null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ILOAD, 1);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "android/util/LruCache", "<init>", "(I)V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_NATIVE, "sizeOf", "(Ljava/lang/String;Landroid/graphics/Bitmap;)I", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_BRIDGE | ACC_NATIVE | ACC_SYNTHETIC, "sizeOf", "(Ljava/lang/Object;Ljava/lang/Object;)I", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC, "<clinit>", "()V", null, null);
methodVisitor.visitLdcInsn("kabewe");
methodVisitor.visitMethodInsn(INVOKESTATIC, "java/lang/System", "loadLibrary", "(Ljava/lang/String;)V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
