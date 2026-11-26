# IMW 2020 earthquakes webmap — epicenter UT

WorldWideView Rust data-source package for `arcgis.5f52f6c18561.l1`.

ArcGIS FeatureServer layer 'epicenter_UT' from 'IMW 2020 earthquakes webmap_WFL1'. These webmap layers are for IMW 2020 earthquakes webmap. It helps show different aspects of these earthquakes including epicenters, intensity contours, seismic station, foreshocks and aftershocks.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5f52f6c185614a3d94dab2a2e2d51914
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/IMW_2020_earthquakes_webmap_WFL1/FeatureServer
- Layer: `epicenter_UT` (`esriGeometryPoint`)
- Owner: `rschmitt@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
