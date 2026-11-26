# Vernal Pools — ME IFW Sugnificant Vernal Pools WM

WorldWideView Rust data-source package for `arcgis.640f8e22ec3e.l0`.

ArcGIS FeatureServer layer 'ME_IFW_SugnificantVernalPools_WM' from 'Vernal Pools'. Vernal pools in the Town of Gray. Subset of Maine Significant Vernal Pols (SVP) from Maine Department of Inland Fisheries and Wildlife. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=640f8e22ec3e4a8ea1b324be292d11c6
- Service: https://services9.arcgis.com/6rdFM2yuFcLY3Shu/arcgis/rest/services/Vernal_Pools/FeatureServer
- Layer: `ME_IFW_SugnificantVernalPools_WM` (`esriGeometryPolygon`)
- Owner: `mabu@graymaine.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
