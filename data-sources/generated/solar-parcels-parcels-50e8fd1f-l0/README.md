# Solar Parcels

WorldWideView Rust data-source package for `arcgis.50e8fd1f81e1.l0`.

ArcGIS FeatureServer layer 'Parcels' from 'Solar Parcels'. Parcels of interest for solar farm development

- ArcGIS item: https://www.arcgis.com/home/item.html?id=50e8fd1f81e14538a21709635a76a153
- Service: https://services.arcgis.com/l483wZ43iEK8alrh/arcgis/rest/services/Solar_Parcels/FeatureServer
- Layer: `Parcels` (`esriGeometryPolygon`)
- Owner: `clancywind`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
