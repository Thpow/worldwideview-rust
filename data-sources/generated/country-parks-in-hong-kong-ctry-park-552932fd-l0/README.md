# Country Parks in Hong Kong — CTRY PARK

WorldWideView Rust data-source package for `arcgis.552932fd3150.l0`.

ArcGIS FeatureServer layer 'CTRY_PARK' from 'Country Parks in Hong Kong'. This layer shows the location of the Country Parks in Hong Kong. It is a subset of the geo-referenced public facility data made available by the Agriculture, Fisheries and Conservation Department (Item updated: May 21, 2026).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=552932fd31504579a471c97a3a1d4b3f
- Service: https://services3.arcgis.com/6j1KwZfY2fZrfNMR/arcgis/rest/services/Country_Parks_in_Hong_Kong/FeatureServer
- Layer: `CTRY_PARK` (`esriGeometryPoint`)
- Owner: `esrichinahk`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
