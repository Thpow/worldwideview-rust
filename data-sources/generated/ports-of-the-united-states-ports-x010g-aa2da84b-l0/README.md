# Ports of the United States — ports x010g

WorldWideView Rust data-source package for `arcgis.aa2da84b4125.l0`.

ArcGIS FeatureServer layer 'ports_x010g' from 'Ports of the United States'. These data are intended for geographic display and analysis at the national level, and for large regional areas. The data should be displayed and analyzed at scales appropriate for 1:1,000,000-scale data. No responsibility is assumed by the National Atlas of the United States in the use of these data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aa2da84b41254ac9bf860aa217d815b3
- Service: https://services.arcgis.com/bDAhvQYMG4WL8O5o/arcgis/rest/services/Ports_of_the_United_States/FeatureServer
- Layer: `ports_x010g` (`esriGeometryPoint`)
- Owner: `kvangraafeiland_oceans`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
