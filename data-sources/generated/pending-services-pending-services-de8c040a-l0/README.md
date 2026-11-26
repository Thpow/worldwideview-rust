# Pending Services

WorldWideView Rust data-source package for `arcgis.de8c040ae53f.l0`.

ArcGIS FeatureServer layer 'Pending_Services' from 'Pending_Services'. Airport traffic service data seen on United States, Puerto Rico, and Virgin Islands' aeronautical charts

- ArcGIS item: https://www.arcgis.com/home/item.html?id=de8c040ae53f4681824dff252775dae9
- Service: https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services/Pending_Services/FeatureServer
- Layer: `Pending_Services` (`esriGeometryPoint`)
- Owner: `AeronauticalInformationServices_FAA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
