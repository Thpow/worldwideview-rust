# NJDOT_Public_Airports: Public_Airports

WorldWideView Rust data-source package for `arcgis.a2d15d9bca5f.l0`.

ArcGIS FeatureServer layer 'Public_Airports' from 'NJDOT_Public_Airports'. This map covers the New Jersey Aviation -Public Airport. This data has 41 Airpost throughout New Jersey 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a2d15d9bca5f4d72af0e416203d2dd95
- Service: https://services.arcgis.com/HggmsDF7UJsNN1FK/arcgis/rest/services/NJDOT_Public_Airports/FeatureServer
- Layer: `Public_Airports` (`esriGeometryPoint`)
- Owner: `NJDOTGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
