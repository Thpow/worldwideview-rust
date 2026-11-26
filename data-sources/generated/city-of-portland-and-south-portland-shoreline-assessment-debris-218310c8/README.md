# City of Portland and South Portland Shoreline Assessment — Debris

WorldWideView Rust data-source package for `arcgis.218310c888bd.l3`.

ArcGIS FeatureServer layer 'Debris' from 'City of Portland and South Portland Shoreline Assessment'. A complete shoreline assessment inventory will be conducted for both Portland and South Portland, including the islands, to classify shoreline types, conditions, and infrastructure. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=218310c888bd431091da07aa38f13e25
- Service: https://services1.arcgis.com/Z84SVYy1QoXoOXkk/arcgis/rest/services/City_of_Portland_and_South_Portland_Shoreline_Assessment/FeatureServer
- Layer: `Debris` (`esriGeometryPoint`)
- Owner: `kdeneault_PortlandME`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
