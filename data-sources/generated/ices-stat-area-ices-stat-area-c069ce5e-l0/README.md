# ICES Stat Area

WorldWideView Rust data-source package for `arcgis.c069ce5e727c.l0`.

ArcGIS FeatureServer layer 'ICES_Stat_Area' from 'ICES Stat Area'. International Council Exploration of the Seas (ICES) statistical area boundaries represent a reporting unit under ICES. ICES reporting area is divided into 65 reporting units known as Statistical Areas formerly known as ICES Divisions. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c069ce5e727c444db8294b98ea399b56
- Service: https://services-eu1.arcgis.com/2zdLB7oo67wV4Ezg/arcgis/rest/services/ICES_Stat_Area/FeatureServer
- Layer: `ICES_Stat_Area` (`esriGeometryPolygon`)
- Owner: `ecunningham@marine.ie_ie_marine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
