# PV1 District Management — Polling Locations

WorldWideView Rust data-source package for `arcgis.13e63094ba83.l20`.

ArcGIS FeatureServer layer 'Polling Locations' from 'PV1_DistrictManagement'. This is a basemap layer containing district information for Hall County, Nebraska. This includes voting precincts, city council wards, county commissioner districts, jurisdiction, school districts, etc.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=13e63094ba834f0fa6a9b0dfdca29e7b
- Service: https://services3.arcgis.com/H1fomogcAqX4720J/arcgis/rest/services/PV1_DistrictManagement/FeatureServer
- Layer: `Polling Locations` (`esriGeometryPoint`)
- Owner: `nickn@grandisland.com`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
