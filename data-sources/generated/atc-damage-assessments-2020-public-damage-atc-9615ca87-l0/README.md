# ATC Damage Assessments 2020 public — damage ATC

WorldWideView Rust data-source package for `arcgis.9615ca87842a.l0`.

ArcGIS FeatureServer layer 'damage_ATC' from 'ATC Damage Assessments 2020 public'. Damage Assessments layer from the Napa Co. Recovery Operations Center. Includes the following 2020 incidents: LNU Lightning Fire Complex and Glass Fire assessments in Napa County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9615ca87842a4521bce1e424baf665e4
- Service: https://services1.arcgis.com/Ko5rxt00spOfjMqj/arcgis/rest/services/ATC_Damage_Assessments_2020_public/FeatureServer
- Layer: `damage_ATC` (`esriGeometryPoint`)
- Owner: `EOC_MGMT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
