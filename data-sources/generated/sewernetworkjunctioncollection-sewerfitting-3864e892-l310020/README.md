# Sewer Network Junction Collection — Sewer Fitting

WorldWideView Rust data-source package for `arcgis.3864e892c4e8.l310020`.

ArcGIS FeatureServer layer 'SewerFitting' from 'SewerNetworkJunctionCollection'. Sewer Network Junction Collection contains layers that function as fittings, allowing for devices or lines to connect to another line at an intermediate vertex.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3864e892c4e8455793789ac9cb6d8a00
- Service: https://services3.arcgis.com/icrWMv7eBkctFu1f/arcgis/rest/services/SewerNetworkJunctionCollection/FeatureServer
- Layer: `SewerFitting` (`esriGeometryPoint`)
- Owner: `dcoley_sarco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
