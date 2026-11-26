# KYTC - Pollinator Plots: Pollinator Plots

WorldWideView Rust data-source package for `arcgis.124d5037c628.l0`.

ArcGIS FeatureServer layer 'Pollinator Plots' from 'KYTC - Pollinator Plots'. The Kentucky Pollinator Plots interactive map displays all tracts of land that have been designated by KYTC and state legislation as environmentally significant in an effort to promote pollinator habitat across the Commonwealth of Kentucky.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=124d5037c62844e380f90bb64e9293d1
- Service: https://services2.arcgis.com/CcI36Pduqd0OR4W9/arcgis/rest/services/Pollinator_Plots/FeatureServer
- Layer: `Pollinator Plots` (`esriGeometryPolygon`)
- Owner: `KYTCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
