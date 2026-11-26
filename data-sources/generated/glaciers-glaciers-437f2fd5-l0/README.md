# Glaciers (PCWA OpenData)

WorldWideView Rust data-source package for `arcgis.437f2fd5df2d.l0`.

ArcGIS FeatureServer layer 'Glaciers' from 'Glaciers'. Generalized polygons for glaciers on Mount Rainier.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=437f2fd5df2d4e48916d123978690c80
- Service: https://services2.arcgis.com/1UvBaQ5y1ubjUPmd/arcgis/rest/services/Glaciers/FeatureServer
- Layer: `Glaciers` (`esriGeometryPolygon`)
- Owner: `PCWA_OpenData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
