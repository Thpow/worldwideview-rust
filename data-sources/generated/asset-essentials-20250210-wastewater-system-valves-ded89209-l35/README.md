# System Valves

WorldWideView Rust data-source package for `arcgis.ded8920988bf.l35`.

ArcGIS FeatureServer layer 'Wastewater: System Valves' from 'Asset Essentials 20250210'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ded8920988bf45f39f9723ddc53a5b4d
- Service: https://services8.arcgis.com/F3eqpl8ixwADS2P2/arcgis/rest/services/Asset_Essentials_20250210/FeatureServer
- Layer: `Wastewater: System Valves` (`esriGeometryPoint`)
- Owner: `consultant_cspb`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
