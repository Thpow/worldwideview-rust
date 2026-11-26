# NCA5 Atlas Global Warming Level 2 deg C — NCA Atlas Counties

WorldWideView Rust data-source package for `arcgis.2f7a8715927b.l0`.

ArcGIS FeatureServer layer 'NCA_Atlas_Counties' from 'NCA5 Atlas Global Warming Level 2 deg C'. This layer provides county summaries from the 5th National Climate Assessment for thresholds of temperature and precipitation compared to the 1991-2020 average for the Global Warming Level 2 deg C or 3.6 deg F.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2f7a8715927b4ba083be450c85f7f761
- Service: https://services3.arcgis.com/0Fs3HcaFfvzXvm7w/arcgis/rest/services/NCA_Atlas_GWL_2C/FeatureServer
- Layer: `NCA_Atlas_Counties` (`esriGeometryPolygon`)
- Owner: `maps_nationalclimate`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
