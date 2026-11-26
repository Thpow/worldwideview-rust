# Soil Liquefaction Susceptibility Map — Liquefaction Susceptibility

WorldWideView Rust data-source package for `arcgis.6efb976c53cc.l0`.

ArcGIS FeatureServer layer 'Liquefaction Susceptibility' from 'Soil Liquefaction Susceptibility Map'. This map depicts liquefaction susceptibility in the CUSEC Member States. It was developed for use in FEMA’s HAZUS loss estimation software and to aid in mitigation and earthquake response planning during the New Madrid Seismic Zone Catastrophic Planning Initiative and National Level Exercise 2011. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6efb976c53cc464d82e5b3d069ff602a
- Service: https://services1.arcgis.com/utFj6xjAHT9GdIit/arcgis/rest/services/Soil_Liquefaction_Susceptibility_Map/FeatureServer
- Layer: `Liquefaction Susceptibility` (`esriGeometryPolygon`)
- Owner: `CUSEC_RCOP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
