# School Districts (awfran kalcounty)

WorldWideView Rust data-source package for `arcgis.56ed8409c64f.l0`.

ArcGIS FeatureServer layer 'SchoolDistricts' from 'SchoolDistricts'. Kalamazoo County school districts

- ArcGIS item: https://www.arcgis.com/home/item.html?id=56ed8409c64f42c28ab5df5ee0597c75
- Service: https://services3.arcgis.com/RGltUbqpl4h9E3Qh/arcgis/rest/services/SchoolDistricts/FeatureServer
- Layer: `SchoolDistricts` (`esriGeometryPolygon`)
- Owner: `awfran_kalcounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
