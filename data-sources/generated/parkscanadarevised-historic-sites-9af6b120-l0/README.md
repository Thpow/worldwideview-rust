# Parks Canada Revised — Historic Sites

WorldWideView Rust data-source package for `arcgis.9af6b12036d0.l0`.

ArcGIS FeatureServer layer 'Historic Sites' from 'ParksCanadaRevised'. This feature service is made up of Parks Canada data on historic sites, national marine conservation areas and national parks.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9af6b12036d0496bafbbe9c4e0f449c9
- Service: https://services.arcgis.com/As5CFN3ThbQpy8Ph/arcgis/rest/services/ParksCanadaRevised/FeatureServer
- Layer: `Historic Sites` (`esriGeometryPoint`)
- Owner: `EsriCanadaEducation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
