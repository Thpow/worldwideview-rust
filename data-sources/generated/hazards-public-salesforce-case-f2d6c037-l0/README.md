# Hazards (Public) — Salesforce Case

WorldWideView Rust data-source package for `arcgis.f2d6c03766c3.l0`.

ArcGIS FeatureServer layer 'Salesforce_Case' from 'Hazards (Public)'. Public layer used by the Explore the Map - English Map. Points represent hazards on the Trail (warning, construction, closure).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f2d6c03766c3438aa09c94e04564ddc5
- Service: https://services2.arcgis.com/rDdKyyk7uludsLpI/arcgis/rest/services/Hazards_Public/FeatureServer
- Layer: `Salesforce_Case` (`esriGeometryPoint`)
- Owner: `mappingtct`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
