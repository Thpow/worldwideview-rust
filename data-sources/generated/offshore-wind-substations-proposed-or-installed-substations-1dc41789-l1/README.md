# Offshore Wind - Substations (Proposed or Installed) — Substations

WorldWideView Rust data-source package for `arcgis.1dc4178929e2.l1`.

ArcGIS FeatureServer layer 'Substations' from 'Offshore Wind - Substations (Proposed or Installed)'. These data represent the proposed or final location of one or more substations supporting an offshore wind farm project. Substations can be those within the offshore lease area or onshore. Proposed locations are subject to change and often represent more than one possible design option for a single project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1dc4178929e2447a82e369d219b8eb52
- Service: https://services7.arcgis.com/G5Ma95RzqJRPKsWL/arcgis/rest/services/Offshore_Wind_-_Proposed_or_Installed_Substations/FeatureServer
- Layer: `Substations` (`esriGeometryPoint`)
- Owner: `BOEM_GeoSEAS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
