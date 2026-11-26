# Cluster Zones — Incident locations

WorldWideView Rust data-source package for `arcgis.bd1b41664690.l1`.

ArcGIS FeatureServer layer 'Incident_locations' from 'Cluster Zones'. Cluster zones within OML18

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bd1b416646904a3ba0f0bd13d916ecb3
- Service: https://services7.arcgis.com/inIUP4u1cGHEtOSj/arcgis/rest/services/Cluster_Zones/FeatureServer
- Layer: `Incident_locations` (`esriGeometryPoint`)
- Owner: `saharagroup`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
