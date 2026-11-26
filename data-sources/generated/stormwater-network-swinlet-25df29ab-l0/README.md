# Stormwater Network — swInlet

WorldWideView Rust data-source package for `arcgis.25df29ab22a2.l0`.

ArcGIS FeatureServer layer 'swInlet' from 'Stormwater Network'. Facilities that capture and convey stormwater and urban runoff.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=25df29ab22a24ae1ade1bcc4efb3a921
- Service: https://ocgis.com/arcpub/rest/services/Flood/Stormwater_Network/FeatureServer
- Layer: `swInlet` (`esriGeometryPoint`)
- Owner: `grewalj`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
