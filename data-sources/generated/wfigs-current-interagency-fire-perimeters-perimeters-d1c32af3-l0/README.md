# WFIGS Current Interagency Fire Perimeters (NIFC Authoritative)

WorldWideView Rust data-source package for `arcgis.d1c32af32123.l0`.

ArcGIS FeatureServer layer 'Perimeters' from 'WFIGS Current Interagency Fire Perimeters'. Best available perimeters for recent and ongoing wildland fires in the United States

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d1c32af3212341869b3c810f1a215824
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/WFIGS_Interagency_Perimeters_Current/FeatureServer
- Layer: `Perimeters` (`esriGeometryPolygon`)
- Owner: `NIFC_Authoritative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
