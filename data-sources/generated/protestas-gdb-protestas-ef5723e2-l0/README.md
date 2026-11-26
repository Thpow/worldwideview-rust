# Protestas

WorldWideView Rust data-source package for `arcgis.ef5723e2109c.l0`.

ArcGIS FeatureServer layer 'PROTESTAS' from 'PROTESTAS_gdb'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ef5723e2109c418ea821a1c9cf0c229b
- Service: https://services6.arcgis.com/lpJCO3ug8HhNiEOV/arcgis/rest/services/PROTESTAS_gdb/FeatureServer
- Layer: `PROTESTAS` (`esriGeometryPolygon`)
- Owner: `Geo.360`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
