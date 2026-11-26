# Contours 1m — Contours 1 metre

WorldWideView Rust data-source package for `arcgis.63aafce16929.l0`.

ArcGIS FeatureServer layer 'Contours_1_metre' from 'Contours_1m'. To provide digital elevation data for use in land administration, emergency management, monitoring of climate change, hydrological modelling, and topographic mapping and in the production of navigational and web based mapping applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=63aafce169294e77ade9343459601d88
- Service: https://services8.arcgis.com/g9mppFwSsmIw9E0Z/arcgis/rest/services/Contours_1m/FeatureServer
- Layer: `Contours_1_metre` (`esriGeometryPolyline`)
- Owner: `MICC_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
