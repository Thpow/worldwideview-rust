# IJC HPAB AGI Phase II — WTP Intake

WorldWideView Rust data-source package for `arcgis.b32b90a94757.l0`.

ArcGIS FeatureServer layer 'WTP Intake' from 'IJC HPAB AGI Phase II: Case Cities Incidence'. This map shows the incidence of acute gastrointestinal illnesses from four cities that draw their raw water from a Great Lake.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b32b90a947574a50a04d09bed459a2aa
- Service: https://services2.arcgis.com/FOAjZu7OcdPEtbC0/arcgis/rest/services/HPAB_AGI_PhaseII_Case_Cities_Incidence/FeatureServer
- Layer: `WTP Intake` (`esriGeometryPoint`)
- Owner: `IJC_Authoritative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
