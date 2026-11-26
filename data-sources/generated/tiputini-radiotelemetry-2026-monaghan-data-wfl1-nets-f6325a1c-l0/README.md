# Tiputini radiotelemetry 2026 Monaghan data — Nets

WorldWideView Rust data-source package for `arcgis.f6325a1cb00d.l0`.

ArcGIS FeatureServer layer 'Nets' from 'Tiputini radiotelemetry 2026 Monaghan data_WFL1'. Margaret Monaghan's (Colorado State University '27) 2026 radiotelemetry project (Ecuador study abroad winter 2026). Projects analyzes the roosting and foraging behavior of neotropical bats at Tiputini research Station, Orellena Province, Ecuador.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f6325a1cb00d46afbf70914620c95c2f
- Service: https://services1.arcgis.com/KNdRU5cN6ENqCTjk/arcgis/rest/services/Tiputini_radiotelemetry_2026_Monaghan_data_WFL1/FeatureServer
- Layer: `Nets` (`esriGeometryPoint`)
- Owner: `maggmon_CSUesri`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
