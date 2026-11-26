# Alaska Community Maps (NOAA OCM) — Communities

WorldWideView Rust data-source package for `arcgis.84376987037b.l5`.

ArcGIS FeatureServer layer 'Communities' from 'Alaska Community Maps (NOAA OCM)'. Updated community maps for Alaska communities. Provided by NOAA Office of Coastal Management in support of Typhoon Halong. 64 communities included in gdb - not all impacted by Typhoon Halong.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=84376987037b4ccfa801ef34c35e4061
- Service: https://services1.arcgis.com/7HDiw78fcUiM2BWn/arcgis/rest/services/Merge_NOAA_OCM_gdb/FeatureServer
- Layer: `Communities` (`esriGeometryPoint`)
- Owner: `AlaskaGeospatialOffice`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
