# SLAMM MV Focus Areas — Focus Area

WorldWideView Rust data-source package for `arcgis.c2539b3c9137.l0`.

ArcGIS FeatureServer layer 'Focus Area' from 'SLAMM MV Focus Areas'. SLAMM data for MV focus areas for years 2011, 2050, & 2070. Sea level rise scenario for 2050 & 2070 is the 'intermediate high' of 2ft (by 2050) and 3ft (by 2070). Wetland categories have been aggregated from original NWI2011/SLAMM categories.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c2539b3c91374891bbd315ca4d7b4111
- Service: https://services1.arcgis.com/FNsEJ848HT5uDOHD/arcgis/rest/services/SLAMM_MV_Focus_Areas/FeatureServer
- Layer: `Focus Area` (`esriGeometryPolygon`)
- Owner: `mvdukes`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
