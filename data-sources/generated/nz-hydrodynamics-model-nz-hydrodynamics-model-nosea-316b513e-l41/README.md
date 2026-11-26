# NZ Hydrodynamics Model — NZ Hydrodynamics Model NoSea

WorldWideView Rust data-source package for `arcgis.316b513e0ac1.l41`.

ArcGIS FeatureServer layer 'NZ_Hydrodynamics_Model_NoSea' from 'NZ_Hydrodynamics_Model'. A polygon layer for the New Zealand Hydrodynamics Model NoSea dataset, showing hydrodynamic model areas across New Zealand. It supports mapping and review of model coverage within GIS applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=316b513e0ac14430821fca8e7e1b148a
- Service: https://services3.arcgis.com/fp1tibNcN9mbExhG/arcgis/rest/services/NZ_Hydrodynamics_Model/FeatureServer
- Layer: `NZ_Hydrodynamics_Model_NoSea` (`esriGeometryPolygon`)
- Owner: `sturmanjd_NIWA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
