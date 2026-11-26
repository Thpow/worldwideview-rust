# Electrical GRID CIV

WorldWideView Rust data-source package for `arcgis.301c40248be6.l0`.

ArcGIS FeatureServer layer 'Electrical_GRID_CIV' from 'Electrical_GRID_CIV'. Electrical Distribution Grid Maps Downloaded from HDX on 13/08/2021 as raster and converted to polygon in order to upload to AGOL (raster uploads currently unavailable in UNEP AGOL subscription) Facebook has produced a model to help map global medium voltage (MV) grid infrastructure, i.e. the distribution lines which connect high-voltage transmissi

- ArcGIS item: https://www.arcgis.com/home/item.html?id=301c40248be64a9d8cf15a7e43bc8c8b
- Service: https://services6.arcgis.com/C0HVLQJI37vYnazu/arcgis/rest/services/Electrical_GRID_CIV/FeatureServer
- Layer: `Electrical_GRID_CIV` (`esriGeometryPolyline`)
- Owner: `sven.schmitz-leuffen_uneplive`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
