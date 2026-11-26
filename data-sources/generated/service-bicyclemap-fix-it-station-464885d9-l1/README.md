# Service BicycleMap — Fix It Station

WorldWideView Rust data-source package for `arcgis.464885d9bd35.l1`.

ArcGIS FeatureServer layer 'Fix It Station' from 'Service_BicycleMap'. This service contains information featured on the static and interactive bicycle map products. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=464885d9bd354c559eb56a734bcc80d5
- Service: https://services1.arcgis.com/Mg7DLdfYcSWIaDnu/arcgis/rest/services/Service_BicycleMap/FeatureServer
- Layer: `Fix It Station` (`esriGeometryPoint`)
- Owner: `gis_lfucg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
