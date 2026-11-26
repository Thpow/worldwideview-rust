# Evacuations: Evacuations

WorldWideView Rust data-source package for `arcgis.d1c19ba6721c.l0`.

ArcGIS FeatureServer layer 'Evacuations' from 'Evacuations'. Evacuation areas for active emergencies in Monterey County, CA. Intended for public use and distribution. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d1c19ba6721c43aeb5b372263103edaa
- Service: https://services2.arcgis.com/nOGTdfb4kF4dZljH/arcgis/rest/services/Evacuations/FeatureServer
- Layer: `Evacuations` (`esriGeometryPolygon`)
- Owner: `GISAdmin_MontereyCo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
