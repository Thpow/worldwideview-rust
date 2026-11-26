# Airports (jgrayson)

WorldWideView Rust data-source package for `arcgis.ad324d389cc0.l0`.

ArcGIS FeatureServer layer 'Airports' from 'Airports'. Airports of the United States, Puerto Rico, and Virgin Islands.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ad324d389cc04acbb4dfdbb0e0806254
- Service: https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services/US_Airport/FeatureServer
- Layer: `Airports` (`esriGeometryPoint`)
- Owner: `jgrayson`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
