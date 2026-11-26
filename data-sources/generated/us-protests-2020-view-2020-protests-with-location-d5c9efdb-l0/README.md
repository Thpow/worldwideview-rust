# US Protests 2020 View — 2020 Protests with Location

WorldWideView Rust data-source package for `arcgis.d5c9efdb1db2.l0`.

ArcGIS FeatureServer layer '2020_Protests_with_Location' from 'US Protests 2020 View'. FeatureLayer with point data representing US protests in 2020, with dates. Source data from countlove.org.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d5c9efdb1db240f0bedc8f8d96515dba
- Service: https://services6.arcgis.com/VqchQRhgtql2vsmO/arcgis/rest/services/US_Protests_2020_1/FeatureServer
- Layer: `2020_Protests_with_Location` (`esriGeometryPoint`)
- Owner: `slutske22`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
