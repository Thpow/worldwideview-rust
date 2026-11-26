# Michigan Radiation Environmental Monitoring Program — MREMP Commercial Nuclear Power Plants

WorldWideView Rust data-source package for `arcgis.cc18db1169b7.l0`.

ArcGIS FeatureServer layer 'MREMP Commercial Nuclear Power Plants' from 'Michigan Radiation Environmental Monitoring Program '. The Michigan Radiation Environmental Monitoring Program (MREMP) has been collecting and analyzing environmental samples around facilities that emit or could emit significant quantities of radioactive material effluents since 1958. MREMP is operated pursuant to MCL 333.13518. Facilities that have been determined to fit the criteria for this program 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cc18db1169b74c4bb5b1df416dc98b62
- Service: https://gisagoegle.state.mi.us/arcgis/rest/services/EGLE/MREMPOpenData/FeatureServer
- Layer: `MREMP Commercial Nuclear Power Plants` (`esriGeometryPoint`)
- Owner: `EgleAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
