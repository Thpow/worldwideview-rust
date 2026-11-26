# Iplcs — Natural Resource Industry

WorldWideView Rust data-source package for `arcgis.161624118f95.l4`.

ArcGIS FeatureServer layer 'Natural Resource Industry' from 'IPLCs'. Indigenous Peoples and Local Communities, or IPLC, are communities that are dependent on natural resources for sustaining livelihoods and culture. We consider three IPLC groups that have the potential to be impacted by conservation decision-making. They include communities with green gentrification potential, indigenous communities, and communities

- ArcGIS item: https://www.arcgis.com/home/item.html?id=161624118f95476b8cc866f6e2a3d7c4
- Service: https://services1.arcgis.com/lDFzr3JyGEn5Eymu/arcgis/rest/services/IPLC_Stakeholders/FeatureServer
- Layer: `Natural Resource Industry` (`esriGeometryPolygon`)
- Owner: `GIS_Help_audubon`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
