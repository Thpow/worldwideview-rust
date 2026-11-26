# Firefly Survey123 Master StoryMap

WorldWideView Rust data-source package for `arcgis.60e3f5d13ea5.l0`.

ArcGIS FeatureServer layer 'Firefly_Survey123_Master_StoryMap' from 'Firefly_Survey123_Master_StoryMap'. The West Virginia Division of Natural Resources conducted a citizen science project throughout 2019-2020 where they asked the public for submissions of firefly observations. This layer contains all of those submissions minus the ones with inaccurate locational information. This layer is for use in publc products as it has been stripped of sensitive

- ArcGIS item: https://www.arcgis.com/home/item.html?id=60e3f5d13ea54306b49d06835a0a3d92
- Service: https://services9.arcgis.com/SQbkdxLkuQJuLGtx/arcgis/rest/services/Firefly_Survey123_Master_StoryMap/FeatureServer
- Layer: `Firefly_Survey123_Master_StoryMap` (`esriGeometryPoint`)
- Owner: `bbachman_WVDNR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
