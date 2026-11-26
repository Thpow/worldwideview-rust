# Fire Locations - Current - View — BCWS ActiveFires Points

WorldWideView Rust data-source package for `arcgis.397a1defe7f0.l0`.

ArcGIS FeatureServer layer 'BCWS_ActiveFires_Points' from 'Fire Locations - Current - View'. Wildfire location points for the current fire season. This includes both active and inactive fires. Data is supplied through various sources and is updated from the operational systems every two hours. These points are rolled over to Historical Fire Points on April 1 of each year. Wildfire data may not reflect the most current fire situation, and t

- ArcGIS item: https://www.arcgis.com/home/item.html?id=397a1defe7f04c2b8ef6511f6c087dbf
- Service: https://services6.arcgis.com/ubm4tcTYICKBpist/arcgis/rest/services/BCWS_ActiveFires_PublicView/FeatureServer
- Layer: `BCWS_ActiveFires_Points` (`esriGeometryPoint`)
- Owner: `databcfme`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
