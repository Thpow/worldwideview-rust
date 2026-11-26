# USGS Stream Gages

WorldWideView Rust data-source package for `arcgis.044ce7e912de.l0`.

ArcGIS FeatureServer layer 'USGS_Stream_Gages' from 'USGS Streamgages'. Streamgage observations of percentile flow classifications contributed by the United States Geological Survey for the state of Missouri.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=044ce7e912de48f79dab66ddbd16c8ec
- Service: https://services5.arcgis.com/SGaxfv2yz6XahOw9/arcgis/rest/services/USGS_Stream_Gages/FeatureServer
- Layer: `USGS_Stream_Gages` (`esriGeometryPoint`)
- Owner: `jake.skinner_mohic`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
