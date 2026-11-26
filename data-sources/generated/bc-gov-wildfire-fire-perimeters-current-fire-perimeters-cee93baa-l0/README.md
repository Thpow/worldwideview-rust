# BC Gov - Wildfire Fire Perimeters Current — Fire Perimeters

WorldWideView Rust data-source package for `arcgis.cee93baacb07.l0`.

ArcGIS FeatureServer layer 'Fire Perimeters' from 'BC Gov - Wildfire Fire Perimeters Current'. Wildfire perimeters for the current fire season, including both active and inactive fires, supplied from various sources. The data is refreshed from operational systems nightly.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cee93baacb074a71becbb16bc15ffdc3
- Service: https://services6.arcgis.com/ubm4tcTYICKBpist/ArcGIS/rest/services/BCWS_FirePerimeters_PublicView/FeatureServer
- Layer: `Fire Perimeters` (`esriGeometryPolygon`)
- Owner: `ThompsonNicolaRegionalDistrict`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
