# Natural Events in Canada — Earthquakes 2012

WorldWideView Rust data-source package for `arcgis.fb8390b4eb31.l0`.

ArcGIS FeatureServer layer 'Earthquakes 2012' from 'Natural Events in Canada'. This map service depicts natural events that have occurred between 2006 and 2012.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fb8390b4eb314d1a87bfff0e6e6ff8c0
- Service: https://services.arcgis.com/As5CFN3ThbQpy8Ph/arcgis/rest/services/NaturalEvents_TEST/FeatureServer
- Layer: `Earthquakes 2012` (`esriGeometryPoint`)
- Owner: `EsriCanadaEducation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
