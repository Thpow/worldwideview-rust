# Utah Grazing Allotments

WorldWideView Rust data-source package for `arcgis.34968cc316cf.l0`.

ArcGIS FeatureServer layer 'Allotments' from 'Utah Grazing Allotments'. Utah grazing allotments managed by BLM and USFS

- ArcGIS item: https://www.arcgis.com/home/item.html?id=34968cc316cf41ed9ad07f5758cfc53a
- Service: https://services3.arcgis.com/yC31bwKMuDkJHWO8/arcgis/rest/services/UtahGrazingAllotments/FeatureServer
- Layer: `Allotments` (`esriGeometryPolygon`)
- Owner: `plpcoadmin_agol`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
