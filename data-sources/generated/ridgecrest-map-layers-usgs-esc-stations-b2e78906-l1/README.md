# Ridgecrest Map Layers — USGS ESC Stations

WorldWideView Rust data-source package for `arcgis.b2e789062661.l1`.

ArcGIS FeatureServer layer 'USGS_ESC_Stations' from 'Ridgecrest Map Layers'. Layers used in the Ridgecrest Map Webmap for the Field Response section of the 2019 Ridgecrest, California Earthquake Sequence storymap.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b2e78906266142828f7b1ec32987428a
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/Ridgecrest_Map_Layers/FeatureServer
- Layer: `USGS_ESC_Stations` (`esriGeometryPoint`)
- Owner: `rschmitt@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
