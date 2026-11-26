# Sewer Network Structure Junction Collection — SewerVault

WorldWideView Rust data-source package for `arcgis.61d56c2e9a99.l900208`.

ArcGIS FeatureServer layer 'SewerVault' from 'SewerNetworkStructureJunctionCollection'. The Sewer Network Structure Junction Collection contains Sewer Manhole Vaults, Sewer Vaults, and a Sewer Lift Stations. All structure junction layers can be either a structural feature that a device is attached to or a container of devices.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=61d56c2e9a99497dab96a8870b465a14
- Service: https://services3.arcgis.com/icrWMv7eBkctFu1f/arcgis/rest/services/SewerNetworkStructureJunctionCollection/FeatureServer
- Layer: `SewerVault` (`esriGeometryPoint`)
- Owner: `dcoley_sarco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
