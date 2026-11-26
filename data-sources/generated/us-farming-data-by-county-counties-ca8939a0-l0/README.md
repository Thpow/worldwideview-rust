# US farming data by county — counties

WorldWideView Rust data-source package for `arcgis.ca8939a0791e.l0`.

ArcGIS FeatureServer layer 'counties' from 'US farming data by county'. 2017 US farming data by county from the Census of Agriculture information

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ca8939a0791e4b5db569edc062e6205d
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/US_farming_byCountry/FeatureServer
- Layer: `counties` (`esriGeometryPolygon`)
- Owner: `Esri_GeoInquiry_APHG`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
