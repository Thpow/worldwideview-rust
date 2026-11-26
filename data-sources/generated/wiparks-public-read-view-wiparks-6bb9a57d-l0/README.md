# WIParks Public READ view — WIParks

WorldWideView Rust data-source package for `arcgis.6bb9a57d3ad4.l0`.

ArcGIS FeatureServer layer 'WIParks' from 'WIParks_PUBLIC_READ_view'. Feature layer representing the location, type and name of Wisconsin parks, forests and recreation areas managed by the Wisconsin Department of Natural Resources (DNR).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6bb9a57d3ad447219a249d09576fc99f
- Service: https://services5.arcgis.com/Ul9AyFFeFTjf08DW/arcgis/rest/services/WIParks_PUBLIC_READ_view/FeatureServer
- Layer: `WIParks` (`esriGeometryPoint`)
- Owner: `Wi_DNR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
