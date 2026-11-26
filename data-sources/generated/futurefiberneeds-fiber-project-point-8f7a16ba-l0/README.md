# Future Fiber Needs — Fiber Project Point

WorldWideView Rust data-source package for `arcgis.8f7a16ba4ab1.l0`.

ArcGIS FeatureServer layer 'Fiber Project Point' from 'FutureFiberNeeds'. Shows City of Dubuque Future Fiber Needs and proposed private company fiber projects.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8f7a16ba4ab141deb54686a3c347828c
- Service: https://maps.cityofdubuque.org/arcgisweb2/rest/services/Eng_Fiber/FutureFiberNeeds/FeatureServer
- Layer: `Fiber Project Point` (`esriGeometryPoint`)
- Owner: `TKress223`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
