# Canada Natural Regions Web — Ecozones

WorldWideView Rust data-source package for `arcgis.d5c81ac22634.l2`.

ArcGIS FeatureServer layer 'Ecozones' from 'CanadaNaturalRegions_Web'. Canada's Natural Regions

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d5c81ac2263445ff8fa420d5b339d33b
- Service: https://services.arcgis.com/As5CFN3ThbQpy8Ph/arcgis/rest/services/CanadaNaturalRegions_Web/FeatureServer
- Layer: `Ecozones` (`esriGeometryPolygon`)
- Owner: `EsriCanadaEducation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
