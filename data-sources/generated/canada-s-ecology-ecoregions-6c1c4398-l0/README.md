# Canada's Ecology — Ecoregions

WorldWideView Rust data-source package for `arcgis.6c1c4398c616.l0`.

ArcGIS FeatureServer layer 'Ecoregions' from 'Canada's Ecology'. This feature layer depicts Canada's ecozones and ecoregions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6c1c4398c6164980ae9520bc32bbda91
- Service: https://services.arcgis.com/As5CFN3ThbQpy8Ph/arcgis/rest/services/CanadaEcology/FeatureServer
- Layer: `Ecoregions` (`esriGeometryPolygon`)
- Owner: `EsriCanadaEducation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
