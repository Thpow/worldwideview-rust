# EFIT Texas — Gage Station Locations

WorldWideView Rust data-source package for `arcgis.83780867ddc4.l0`.

ArcGIS FeatureServer layer 'Gage Station Locations' from 'EFIT_Texas'. The Texas EFIT map focuses on the intersection between hydrologic alteration and streamflow conservation/restoration strategies with a focus on permitted water, permitted water use, and permitted water availability.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=83780867ddc445468617dcc1f081d2fa
- Service: https://services1.arcgis.com/1mtXwieMId59thmg/arcgis/rest/services/EFIT_Texas/FeatureServer
- Layer: `Gage Station Locations` (`esriGeometryPoint`)
- Owner: `TPWD_CoastalFisheries`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
