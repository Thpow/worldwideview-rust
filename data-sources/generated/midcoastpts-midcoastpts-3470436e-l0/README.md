# MidCoastPts

WorldWideView Rust data-source package for `arcgis.3470436e7abe.l0`.

ArcGIS FeatureServer layer 'MidCoastPts' from 'MidCoastPts'. This dataset was created for the Emergency Services Communication Bureau as a digital location and database of addressable structures and locations for mapping, emergency call routing, analysis and other related 9-1-1 applications. This dataset is updated on a daily basis and complies with NENA i3 Standards.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3470436e7abe4e2eae9ca4131b817a03
- Service: https://services1.arcgis.com/PbxdWcUY1TFauNzT/arcgis/rest/services/MidCoastPts/FeatureServer
- Layer: `MidCoastPts` (`esriGeometryPoint`)
- Owner: `KateBeard`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
