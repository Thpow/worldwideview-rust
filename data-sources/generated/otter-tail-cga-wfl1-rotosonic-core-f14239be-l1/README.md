# Otter Tail CGA — Rotosonic Core

WorldWideView Rust data-source package for `arcgis.f14239bedefe.l1`.

ArcGIS FeatureServer layer 'Rotosonic Core' from 'Otter Tail CGA_WFL1'. County Geologic Atlas for Otter Tail County, Minnesota

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f14239bedefe4871a5fa059c3d206c99
- Service: https://services.arcgis.com/8df8p0NlLFEShl0r/arcgis/rest/services/Otter_Tail_CGA_WFL1/FeatureServer
- Layer: `Rotosonic Core` (`esriGeometryPoint`)
- Owner: `franc944_UMN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
