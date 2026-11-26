# Signage Public — Signs

WorldWideView Rust data-source package for `arcgis.c8673013c46d.l0`.

ArcGIS FeatureServer layer 'Signs' from 'Signage Public'. Lake Metroparks Signage

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c8673013c46d41b489ad9199852284cd
- Service: https://services5.arcgis.com/rSEU73LH8rcqHJ12/arcgis/rest/services/Signage_Public_2024/FeatureServer
- Layer: `Signs` (`esriGeometryPoint`)
- Owner: `lmpgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
