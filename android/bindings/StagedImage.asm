classWriter.visit(V11, ACC_FINAL | ACC_SUPER, "app/kabewe/engine/StagedImage", null, "java/lang/Object", new String[] { "java/lang/AutoCloseable" });
classWriter.visitInnerClass("java/lang/invoke/MethodHandles$Lookup", "java/lang/invoke/MethodHandles", "Lookup", ACC_PUBLIC | ACC_FINAL | ACC_STATIC);
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_STATIC, "MAX_BYTES", "I", null, Integer.valueOf(16777216));
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(0, "file", "Ljava/io/File;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PRIVATE, "hash", "[B", null, null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE, "<init>", "(Ljava/io/File;)V", null, new String[] { "java/io/IOException" });
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "java/lang/Object", "<init>", "()V", false);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "app/kabewe/engine/StagedImage", "rustInit", "(Ljava/io/File;)V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_NATIVE, "digest", "()[B", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "download", "(Ljava/io/File;Ljava/util/function/BooleanSupplier;Ljava/util/concurrent/Callable;)Lapp/kabewe/engine/StagedImage;", "(Ljava/io/File;Ljava/util/function/BooleanSupplier;Ljava/util/concurrent/Callable<Ljava/io/InputStream;>;)Lapp/kabewe/engine/StagedImage;", new String[] { "java/lang/Exception" });
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "local", "(Ljava/io/File;Ljava/io/InputStream;)Lapp/kabewe/engine/StagedImage;", null, new String[] { "java/lang/Exception" });
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_NATIVE, "copy", "(Ljava/io/InputStream;Ljava/util/function/BooleanSupplier;)V", null, new String[] { "java/lang/Exception" });
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_NATIVE, "close", "()V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_STATIC | ACC_NATIVE, "lambda$local$1", "()Z", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_STATIC | ACC_NATIVE, "lambda$download$0", "(Ljava/io/File;Ljava/util/concurrent/Callable;Ljava/util/function/BooleanSupplier;)Lapp/kabewe/engine/StagedImage;", null, new String[] { "java/lang/Exception" });
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_NATIVE, "rustInit", "(Ljava/io/File;)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_STATIC, "bind0", "(Ljava/io/File;Ljava/util/concurrent/Callable;Ljava/util/function/BooleanSupplier;)Ljava/util/concurrent/Callable;", null, null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitVarInsn(ALOAD, 2);
methodVisitor.visitInvokeDynamicInsn("call", "(Ljava/io/File;Ljava/util/concurrent/Callable;Ljava/util/function/BooleanSupplier;)Ljava/util/concurrent/Callable;", new Handle(Opcodes.H_INVOKESTATIC, "java/lang/invoke/LambdaMetafactory", "metafactory", "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/invoke/MethodType;Ljava/lang/invoke/MethodType;Ljava/lang/invoke/MethodHandle;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/CallSite;", false), new Object[]{Type.getType("()Ljava/lang/Object;"), new Handle(Opcodes.H_INVOKESTATIC, "app/kabewe/engine/StagedImage", "lambda$download$0", "(Ljava/io/File;Ljava/util/concurrent/Callable;Ljava/util/function/BooleanSupplier;)Lapp/kabewe/engine/StagedImage;", false), Type.getType("()Lapp/kabewe/engine/StagedImage;")});
methodVisitor.visitInsn(ARETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_STATIC, "bind1", "()Ljava/util/function/BooleanSupplier;", null, null);
methodVisitor.visitInvokeDynamicInsn("getAsBoolean", "()Ljava/util/function/BooleanSupplier;", new Handle(Opcodes.H_INVOKESTATIC, "java/lang/invoke/LambdaMetafactory", "metafactory", "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/invoke/MethodType;Ljava/lang/invoke/MethodType;Ljava/lang/invoke/MethodHandle;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/CallSite;", false), new Object[]{Type.getType("()Z"), new Handle(Opcodes.H_INVOKESTATIC, "app/kabewe/engine/StagedImage", "lambda$local$1", "()Z", false), Type.getType("()Z")});
methodVisitor.visitInsn(ARETURN);
methodVisitor.visitMaxs(0, 0);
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
