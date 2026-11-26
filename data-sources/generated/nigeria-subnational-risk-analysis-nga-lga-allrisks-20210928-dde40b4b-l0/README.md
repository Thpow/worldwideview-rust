# Nigeria SubNational Risk Analysis

WorldWideView Rust data-source package for `arcgis.dde40b4b5c04.l0`.

ArcGIS FeatureServer layer 'nga_lga_allrisks_20210928' from 'Nigeria SubNational Risk Analysis'. Layer showing different threats (floods, epidemics, conflicts) identified with high, medium, low risks for all local government areas or LGAs (admin level2) in Nigeria

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dde40b4b5c04416ca0f0ef2b9df50d25
- Service: https://services3.arcgis.com/7J7WB6yJX0pYke9q/arcgis/rest/services/Nigeria_SubNational_Risk_Analysis/FeatureServer
- Layer: `nga_lga_allrisks_20210928` (`esriGeometryPolygon`)
- Owner: `bnorrito_UNICEF`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
