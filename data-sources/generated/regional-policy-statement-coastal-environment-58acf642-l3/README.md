# Regional Policy Statement — Coastal Environment

WorldWideView Rust data-source package for `arcgis.58acf642bbe4.l3`.

ArcGIS FeatureServer layer 'Coastal Environment' from 'Regional Policy Statement'. The Regional Policy Statement shows the broad direction for managing Northland's natural and physical resources. These include land, water, air, soil, minerals, plants, animals and all built structures in the Northland region. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=58acf642bbe4481aaec7ffd566541f22
- Service: https://services2.arcgis.com/J8errK5dyxu7Xjf7/arcgis/rest/services/RegionalPolicyStatement/FeatureServer
- Layer: `Coastal Environment` (`esriGeometryPolyline`)
- Owner: `NRC_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
