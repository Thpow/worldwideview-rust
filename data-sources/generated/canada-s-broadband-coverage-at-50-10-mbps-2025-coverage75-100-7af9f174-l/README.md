# Coverage75 100

WorldWideView Rust data-source package for `arcgis.7af9f17450f5.l0`.

ArcGIS FeatureServer layer 'Coverage75_100' from 'Canada's broadband coverage at 50/10 Mbps (2025)'. The National Broadband Data represents coverage across Canada for existing broadband service providers with their associated technology types. This layer displays the percentages of the population across Canada receiving a download/upload speed of 50/10 Mbps.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7af9f17450f54fd193e8cb2ea7c59f70
- Service: https://services.arcgis.com/wjcPoefzjpzCgffS/arcgis/rest/services/NationalBroadbandCoverage_gdb/FeatureServer
- Layer: `Coverage75_100` (`esriGeometryPolygon`)
- Owner: `EsriCanadaContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
