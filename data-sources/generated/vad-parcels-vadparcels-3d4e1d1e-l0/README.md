# VAD Parcels

WorldWideView Rust data-source package for `arcgis.3d4e1d1ea043.l0`.

ArcGIS FeatureServer layer 'VADParcels' from 'VAD Parcels'. Parcels enrolled in the Voluntary Ag program in Sampson County, NC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3d4e1d1ea04345eb981526ed225ddd18
- Service: https://services3.arcgis.com/fM4kjZmPOS4ay2Ff/arcgis/rest/services/VAD_Parcels/FeatureServer
- Layer: `VADParcels` (`esriGeometryPolygon`)
- Owner: `SampsonCountyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
