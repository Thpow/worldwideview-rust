# Coastal Superficial Geology

WorldWideView Rust data-source package for `arcgis.f5334d07c211.l0`.

ArcGIS FeatureServer layer 'Superficial Geology' from 'Coastal Superficial Geology'. A Northern Ireland wide coastal geological dataset, detailing the superficial geology. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f5334d07c2114e6dadbe0db8fd3f8cfc
- Service: https://services-eu1.arcgis.com/kswen6BYexuc1SUk/arcgis/rest/services/Superficial_Geology/FeatureServer
- Layer: `Superficial Geology` (`esriGeometryPolygon`)
- Owner: `DAERA_OpenContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
