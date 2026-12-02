// Jackson: if you MUST accept polymorphic types, allowlist them
PolymorphicTypeValidator ptv = BasicPolymorphicTypeValidator.builder()
    .allowIfSubType("com.example.events.")       // your package only
    .build();
ObjectMapper mapper = JsonMapper.builder()
    .activateDefaultTyping(ptv, ObjectMapper.DefaultTyping.NON_FINAL)
    .build();
// Better: no default typing at all; @JsonTypeInfo on a sealed base type.

// SnakeYAML 2.x: SafeConstructor builds only maps, lists and scalars
Yaml yaml = new Yaml(new SafeConstructor(new LoaderOptions()));
Map<String, Object> config = yaml.load(untrustedText);

// Whole JVM: a global serialization filter as a safety net (JDK 9+)
//   java -Djdk.serialFilter='maxdepth=20;!org.apache.commons.**' \
//        -jar app.jar
