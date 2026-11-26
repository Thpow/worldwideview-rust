# Port of Entry Locations: Port of Entry Locations

WorldWideView Rust data-source package for `arcgis.8af40c17bfbc.l0`.

ArcGIS FeatureServer layer 'Port of Entry Locations' from 'Port of Entry Locations'. This layer consists of points and represents Port of Entry locations throughout Colorado.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8af40c17bfbc475096498f8f462af5ce
- Service: https://services.arcgis.com/yzB9WM8W0BO3Ql7d/arcgis/rest/services/POELocations/FeatureServer
- Layer: `Port of Entry Locations` (`esriGeometryPoint`)
- Owner: `Freight_GIS_CDOT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
