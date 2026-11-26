# Foreign Trade Zone Sites

WorldWideView Rust data-source package for `arcgis.e472c9135159.l0`.

ArcGIS FeatureServer layer 'FTZ_Sites_2019_08_26' from 'Foreign Trade Zone Sites'. Oklahoma's Foreign Trade Zones Points of Contact & Qualified Zones are designated areas which, for Customs purposes, are considered outside the U.S. Almost any imported merchandise can be brought into a Zone, for almost any kin

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e472c913515944d2a9014fe423a35cb6
- Service: https://services5.arcgis.com/ZTbCl7IqVy1LQh5d/arcgis/rest/services/FTZ_Sites_2019_08_26/FeatureServer
- Layer: `FTZ_Sites_2019_08_26` (`esriGeometryPoint`)
- Owner: `dat.nguyen`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
