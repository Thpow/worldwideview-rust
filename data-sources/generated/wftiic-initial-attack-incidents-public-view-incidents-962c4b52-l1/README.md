# Wftiic Initial Attack Incidents - Public View — Incidents

WorldWideView Rust data-source package for `arcgis.962c4b52be00.l1`.

ArcGIS FeatureServer layer 'Incidents' from 'WFTIIC Initial Attack Incidents - Public View'. Public view of point locations for all California reported wildland fires in the last 24 hours. Data is sourced from IRWIN and Pulsepoint.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=962c4b52be004e34a88b28fbfae5684a
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/IRWIN_Alerts_Public_View/FeatureServer
- Layer: `Incidents` (`esriGeometryPoint`)
- Owner: `WFTIIC_DM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
