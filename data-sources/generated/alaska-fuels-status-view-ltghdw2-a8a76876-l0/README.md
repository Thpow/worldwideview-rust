# Alaska Fuels Status View — Ltghdw2

WorldWideView Rust data-source package for `arcgis.a8a768765e37.l0`.

ArcGIS FeatureServer layer 'LTGHDW2' from 'Alaska Fuels Status View'. Alaska fuels status for whether a Red Flag Warning is needed if conditions meet the Hot/Dry/Windy or abundant lightning criteria.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a8a768765e374149aa6e1e62a9ab83e7
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/Alaska_Fuels_Status_View/FeatureServer
- Layer: `LTGHDW2` (`esriGeometryPolygon`)
- Owner: `USWFS_AK_Authoritative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
