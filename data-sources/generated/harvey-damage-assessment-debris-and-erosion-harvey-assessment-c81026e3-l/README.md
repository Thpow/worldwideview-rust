# Harvey Damage Assessment - Debris and Erosion — Harvey Assessment

WorldWideView Rust data-source package for `arcgis.c81026e3a53d.l0`.

ArcGIS FeatureServer layer 'Harvey Assessment' from 'Harvey Damage Assessment - Debris and Erosion'. Public view of HCFCD's post Hurricane Harvey damage assessment.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c81026e3a53d4cd19c20dd824a33a0ba
- Service: https://services2.arcgis.com/nLl0k0Mja5hnSeSl/arcgis/rest/services/HarveyAssessment_DebrisRemoved/FeatureServer
- Layer: `Harvey Assessment` (`esriGeometryPoint`)
- Owner: `Matthew.Barr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
