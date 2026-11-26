# Natuurlijke vegetatie biomen — Biomes

WorldWideView Rust data-source package for `arcgis.3f2db674eac5.l0`.

ArcGIS FeatureServer layer 'Biomes' from 'Natuurlijke vegetatie biomen'. Global biomes describes climate and biologically similar areas useful for understanding large areas of the world that share a large majority of their species, dynamics, and environmental conditions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3f2db674eac54f01ba20b1220686ca93
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/GlobalBiomes/FeatureServer
- Layer: `Biomes` (`esriGeometryPolygon`)
- Owner: `Favie002_uni_utrecht`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
