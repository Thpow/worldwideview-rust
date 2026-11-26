# Biomas

WorldWideView Rust data-source package for `arcgis.8b8d085befca.l0`.

ArcGIS FeatureServer layer 'Biomas' from 'Biomas'. biogeography, biodiversity conservation and priority setting.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8b8d085befca48aeaaf7b146bdf67cf0
- Service: https://services9.arcgis.com/qysCMWO6fqQDukL1/arcgis/rest/services/Biomas/FeatureServer
- Layer: `Biomas` (`esriGeometryPolygon`)
- Owner: `analisis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
